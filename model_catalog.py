"""Model catalogs exposed by the official local CLIs."""
import asyncio
import json
import re
import subprocess
import tempfile

from engine import HIDE_WINDOW, MODEL_ID, executable, provider_env

CLAUDE_ALIASES = ("opus", "sonnet", "haiku")


def list_models(provider):
    if provider == "Codex":
        with tempfile.TemporaryDirectory(prefix="ai-orch-catalog-") as cwd:
            models = asyncio.run(codex_server(cwd, fetch_codex_models))
    elif provider == "Antigravity":
        proc = subprocess.run(
            [executable(provider), "models"], capture_output=True, encoding="utf-8",
            errors="replace", timeout=30, creationflags=HIDE_WINDOW, env=provider_env(provider),
        )
        if proc.returncode:
            raise RuntimeError((proc.stderr or proc.stdout).strip()[-1800:])
        models = re.findall(r"^[ \t]*(\S+)(?:\t|[ ]{2,})\S", proc.stdout, re.MULTILINE)
    else:
        raise ValueError("Bu sağlayıcı için otomatik liste uygulanmadı.")
    valid = tuple(dict.fromkeys(model for model in models if MODEL_ID.fullmatch(model)))
    if not valid:
        raise RuntimeError(f"{provider} kullanılabilir model kimliği döndürmedi.")
    return valid


def codex_request(method):
    async def fetch(request):
        return await request(method, {})

    with tempfile.TemporaryDirectory(prefix="ai-orch-codex-") as cwd:
        return asyncio.run(codex_server(cwd, fetch))


async def fetch_codex_models(request):
    models = []
    params = {"includeHidden": False, "limit": 100}
    while True:
        page = await request("model/list", params)
        models.extend(item["model"] for item in page["data"])
        cursor = page.get("nextCursor")
        if not cursor:
            return models
        params["cursor"] = cursor


async def codex_server(cwd, fetch):
    process = await asyncio.create_subprocess_exec(
        executable("Codex"), "-c", 'model_provider="openai"', "app-server", "--listen", "stdio://",
        cwd=cwd, stdin=asyncio.subprocess.PIPE,
        stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.DEVNULL,
        creationflags=HIDE_WINDOW, env=provider_env("Codex"),
    )

    async def send(method, params, request_id=None):
        message = {"method": method, "params": params}
        if request_id is not None:
            message["id"] = request_id
        process.stdin.write((json.dumps(message) + "\n").encode("utf-8"))
        await process.stdin.drain()

    async def read(request_id):
        while line := await process.stdout.readline():
            message = json.loads(line)
            if message.get("id") != request_id:
                continue
            if "error" in message:
                raise RuntimeError(f"Codex App Server: {message['error'].get('message', 'İstek başarısız.')}")
            return message["result"]
        raise RuntimeError("Codex App Server yanıt vermeden kapandı.")

    async def exchange():
        await send("initialize", {"clientInfo": {
            "name": "ai_orchestrator", "title": "AI Orchestrator", "version": "0.3.1",
        }}, 0)
        await read(0)
        await send("initialized", {})
        request_id = 0

        async def request(method, params):
            nonlocal request_id
            request_id += 1
            await send(method, params, request_id)
            return await read(request_id)

        return await fetch(request)

    try:
        return await asyncio.wait_for(exchange(), timeout=30)
    except asyncio.TimeoutError as exc:
        raise RuntimeError("Codex App Server 30 saniyede yanıt vermedi.") from exc
    finally:
        process.stdin.close()
        try:
            await asyncio.wait_for(process.wait(), timeout=2)
        except asyncio.TimeoutError:
            if process.returncode is None:
                try:
                    process.kill()
                except ProcessLookupError:
                    pass
            await process.wait()
