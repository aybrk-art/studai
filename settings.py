"""Read v0.1 preferences and save agent settings atomically."""
import json
from dataclasses import asdict
from pathlib import Path
from tempfile import NamedTemporaryFile

from engine import AGENT_ID, Agent, DEFAULTS, PROVIDERS, ROLES

CONFIG = Path.home() / ".ai-orchestrator-v02.json"
LEGACY_CONFIG = Path.home() / ".ai-orchestrator-v01.json"


def default_agents():
    return {
        key: Agent(provider, model, ROLES.get(key, "Ana yönetici"), provider != "Claude Code")
        for key, (provider, model) in DEFAULTS.items()
    }


def load_agents(path=CONFIG, legacy_path=LEGACY_CONFIG):
    defaults = default_agents()
    legacy = not path.exists()
    try:
        payload = json.loads((legacy_path if legacy else path).read_text(encoding="utf-8"))
    except FileNotFoundError:
        return defaults
    if not isinstance(payload, dict):
        raise ValueError("Ayar dosyası geçersiz.")
    records = payload if legacy else payload.get("agents")
    if not isinstance(records, dict):
        raise ValueError("Ajan listesi geçersiz.")

    agents = defaults.copy() if legacy else {}
    for key, record in records.items():
        if not AGENT_ID.fullmatch(key) or not isinstance(record, dict):
            raise ValueError("Ajan kaydı geçersiz.")
        fallback = defaults.get(key, Agent("Codex", role=key))
        provider = record.get("provider", fallback.provider)
        model = record.get("model", fallback.model)
        role = record.get("role", fallback.role)
        enabled = record.get("enabled", True)
        if not isinstance(provider, str) or provider not in PROVIDERS or not isinstance(model, str) or not isinstance(role, str):
            raise ValueError("Ajanın sağlayıcısı, modeli veya rolü geçersiz.")
        if not isinstance(enabled, bool) or not role.strip():
            raise ValueError("Ajanın rolü veya etkinlik durumu geçersiz.")
        agents[key] = Agent(provider, model, role, key == "main" or enabled)
    agents.setdefault("main", defaults["main"])
    return agents


def save_agents(agents, path=CONFIG):
    record = {"agents": {key: asdict(agent) for key, agent in agents.items()}}
    stream = NamedTemporaryFile(mode="w", encoding="utf-8", dir=path.parent, delete=False)
    temporary = Path(stream.name)
    try:
        with stream:
            json.dump(record, stream, ensure_ascii=False, indent=2)
            stream.write("\n")
        temporary.replace(path)
    finally:
        temporary.unlink(missing_ok=True)
