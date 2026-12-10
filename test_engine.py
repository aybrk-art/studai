import json
import os
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Barrier
from urllib.request import Request, urlopen

from engine import Agent, arguments, parse_agy, parse_plan, orchestrate, windows_codex
from settings import load_agents, save_agents
class Test(unittest.TestCase):
    def test_args(self):
        self.assertIn('opus',arguments(Agent('Claude Code','opus')))
        self.assertIn('read-only',arguments(Agent('Codex','')))
        self.assertIn('plan',arguments(Agent('Antigravity','')))
        with self.assertRaises(ValueError): arguments(Agent('Codex','x & echo evil'))

    def test_windows_codex_uses_npm_native_binary_over_desktop_and_shims(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            desktop = root / "WindowsApps" / "OpenAI.Codex_test" / "app" / "resources"
            desktop.mkdir(parents=True)
            (desktop / "codex.exe").touch()
            roaming = root / "Roaming"
            npm = roaming / "npm"
            package = npm / "node_modules" / "@openai" / "codex"
            vendor = package / "node_modules" / "@openai" / "codex-win32-x64" / "vendor"
            binary = vendor / "x86_64-pc-windows-msvc" / "bin" / "codex.exe"
            binary.parent.mkdir(parents=True)
            binary.touch()
            (npm / "codex.cmd").touch()
            path = os.pathsep.join((str(desktop), str(npm)))
            self.assertEqual(windows_codex({"PATH": path}, "AMD64"), binary.resolve())
            self.assertEqual(windows_codex({"PATH": str(desktop), "APPDATA": str(roaming)}, "AMD64"), binary.resolve())
            self.assertIsNone(windows_codex({"PATH": str(desktop)}, "AMD64"))
    def test_plan(self):
        self.assertEqual(parse_plan('{"tasks":[{"role":"ui","task":"design"},{"role":"ui","task":"duplicate"},{"role":"bad","task":"no"}]}',{'ui'}),[('ui','design')])
    def test_agy(self):
        self.assertEqual(parse_agy(json.dumps({'event':'result','result':{'status':'SUCCESS','response':'ok'}})),'ok')
    def test_orchestration(self):
        calls=[]
        def mock(a,p):
            calls.append(a.provider)
            return ['{"answer":"","tasks":[{"role":"ui","task":"design"}]}','layout','final'][len(calls)-1]
        self.assertEqual(orchestrate('design',{'main':Agent('Claude Code'),'ui':Agent('Antigravity')},[],lambda x:None,mock),'final')
        self.assertEqual(calls,['Claude Code','Antigravity','Claude Code'])
    def test_direct(self):
        self.assertEqual(orchestrate('hi',{'main':Agent('Codex')},[],lambda x:None,lambda a,p:'{"answer":"hi","tasks":[]}'),'hi')

    def test_parallel_dynamic_agents_and_failure_events(self):
        parallel = Barrier(2, timeout=5)
        events = []
        agents = {
            "main": Agent("Codex", "manager"),
            "designer": Agent("Antigravity", "design", "Etkileşim tasarımı"),
            "reviewer": Agent("Codex", "review", "Erişilebilirlik"),
            "disabled": Agent("Codex", "off", "Kapalı", False),
        }

        def call(agent, prompt):
            if agent.model == "manager" and "Uzman listesi" in prompt:
                self.assertIn("Etkileşim tasarımı", prompt)
                self.assertNotIn('"agent_id": "disabled"', prompt)
                return json.dumps({"tasks": [
                    {"agent_id": key, "task": "İncele"}
                    for key in ("designer", "reviewer", "disabled")
                ]})
            if agent.model == "manager":
                self.assertIn("erişim reddedildi", prompt)
                self.assertLess(prompt.index('"agent_id": "designer"'), prompt.index('"agent_id": "reviewer"'))
                return "Sonuç"
            parallel.wait()
            if agent.model == "review":
                raise RuntimeError("erişim reddedildi")
            return "Tasarım yanıtı"

        result = orchestrate("İncele", agents, [], lambda _: None, call, on_task=events.append, max_workers=2)
        self.assertEqual(result, "Sonuç")
        self.assertEqual([event.status for event in events[:2]], ["queued", "queued"])
        self.assertEqual({event.detail for event in events if event.detail}, {"Tasarım yanıtı", "erişim reddedildi"})

    def test_settings_migrate_and_preserve_added_and_deleted_agents(self):
        with TemporaryDirectory() as directory:
            current = Path(directory) / "v02.json"
            legacy = Path(directory) / "v01.json"
            legacy.write_text(json.dumps({"main": {"provider": "Codex", "model": "custom"}}), encoding="utf-8")
            agents = load_agents(current, legacy)
            self.assertEqual(agents["main"], Agent("Codex", "custom", "Ana yönetici"))
            del agents["ui"]
            agents["animation"] = Agent("Codex", role="Özel animasyon", enabled=False)
            save_agents(agents, current)
            self.assertEqual(load_agents(current, legacy), agents)
            self.assertTrue(legacy.exists())

    def test_antigravity_native_manager_delegates_through_scoped_tool(self):
        events = []
        agents = {"main": Agent("Antigravity", "opus"), "review": Agent("Antigravity", "sonnet")}

        def call(agent, prompt, **options):
            if agent.model == "sonnet":
                return "Ajan sonucu"
            self.assertNotIn("Sadece JSON", prompt)
            self.assertEqual(options["allowed_mcp"], "mcp(ai-orchestrator/delegate_tasks)")
            with TemporaryDirectory() as directory:
                workspace = Path(directory)
                options["prepare_workspace"](workspace)
                config = json.loads((workspace / ".agents" / "mcp_config.json").read_text(encoding="utf-8"))
                url = config["mcpServers"]["ai-orchestrator"]["serverUrl"]
                body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
                    "name": "delegate_tasks", "arguments": {"tasks": [{"agent_id": "review", "task": "İncele"}]},
                }}).encode("utf-8")
                request = Request(url, data=body, headers={"Content-Type": "application/json"})
                with urlopen(request, timeout=3) as response:
                    reply = json.load(response)
                self.assertIn("Ajan sonucu", reply["result"]["content"][0]["text"])
                with urlopen(request, timeout=3) as response:
                    self.assertEqual(json.load(response)["error"]["code"], -32602)
            return "Sonuç"

        result = orchestrate("İncele", agents, [], lambda _: None, call, on_task=events.append)
        self.assertEqual(result, "Sonuç")
        self.assertEqual([event.status for event in events], ["queued", "running", "completed"])

if __name__=='__main__':unittest.main()
