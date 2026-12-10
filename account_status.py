"""Read local account and quota state without exposing account identifiers."""
import json
import subprocess
import tempfile
from datetime import datetime
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError

from engine import HIDE_WINDOW, executable, provider_env
from model_catalog import codex_request


def local_command(provider, *args):
    with tempfile.TemporaryDirectory(prefix="ai-orch-account-") as cwd:
        result = subprocess.run(
            [executable(provider), *args], capture_output=True, encoding="utf-8",
            errors="replace", creationflags=HIDE_WINDOW, env=provider_env(provider), cwd=cwd, timeout=30,
        )
    return result


def cli_version(provider):
    result = local_command(provider, "--version")
    if result.returncode or not result.stdout.strip():
        raise RuntimeError("CLI sürümü okunamadı.")
    return result.stdout.strip().splitlines()[0]


def claude_account():
    result = local_command("Claude Code", "auth", "status", "--json")
    return json.loads(result.stdout)


def antigravity_quota():
    result = local_command(
        "Antigravity", "--settings", '{"useG1Credits":false,"modelProvider":"","disableSlashCommands":false}',
        "-p", "/usage", "--output-format", "json",
    )
    payload = json.loads(result.stdout)
    if result.returncode or payload.get("status") != "SUCCESS":
        raise RuntimeError(payload.get("error") or "Antigravity kotası alınamadı.")
    groups = payload.get("command", {}).get("data", {}).get("groups", [])
    if not groups:
        raise RuntimeError("Antigravity, hesap için plan kotası bildirmedi.")
    return groups


def require_plan(provider, *, check_quota=False):
    if provider == "Antigravity":
        groups = antigravity_quota()
        bucket_ids = {bucket.get("id") for group in groups for bucket in group.get("buckets", [])}
        if not bucket_ids.intersection({"gemini-weekly", "3p-weekly", "gemini-5h", "3p-5h"}):
            raise RuntimeError("Antigravity plan kotası doğrulanamadı. Kişisel Google oturumunu seç.")
    elif provider == "Codex":
        result = local_command("Codex", "login", "status")
        if result.returncode or "using ChatGPT" not in result.stdout + result.stderr:
            raise RuntimeError("Codex için ChatGPT oturumu gerekli. Resmi CLI bağlantılarından giriş yap.")
        if check_quota:
            quotas = codex_request("account/rateLimits/read")
            shared = (quotas.get("rateLimitsByLimitId") or {}).get("codex") or quotas.get("rateLimits") or {}
            windows = [shared[key] for key in ("primary", "secondary") if shared.get(key)]
            if any(isinstance(window.get("usedPercent"), (int, float)) and window["usedPercent"] >= 100 for window in windows):
                raise RuntimeError("Codex'in ChatGPT plan kotası dolu. Kota yenilenince tekrar dene.")
    else:
        account = claude_account()
        plan = (account.get("subscriptionType") or "").lower()
        if not account.get("loggedIn") or account.get("apiProvider") != "firstParty" or plan in {"", "free"}:
            raise RuntimeError("Claude Code için desteklenen bir Claude aboneliğiyle CLI oturumu gerekli.")


def reset_label(timestamp):
    if not timestamp:
        return "yenilenme zamanı bildirilmedi"
    if isinstance(timestamp, str):
        moment = datetime.fromisoformat(timestamp.replace("Z", "+00:00"))
    else:
        moment = datetime.fromtimestamp(timestamp).astimezone()
    try:
        moment = moment.astimezone(ZoneInfo("Europe/Istanbul"))
    except ZoneInfoNotFoundError:
        moment = moment.astimezone()
    return moment.strftime("%d.%m %H:%M %Z")


def status_text(provider):
    if provider == "Antigravity":
        lines = []
        for group in antigravity_quota():
            lines.append(group["name"])
            for bucket in group.get("buckets", []):
                fraction = bucket.get("remaining_fraction")
                remaining = "bildirilmedi" if fraction is None else f"%{round(fraction * 100, 1):g}"
                window = {"5h": "5 saat", "weekly": "Haftalık"}.get(bucket.get("window"), bucket["name"])
                lines.append(f"  {window} kalan {remaining} · {reset_label(bucket.get('reset_time'))}")
        return "\n".join(lines)
    if provider == "Codex":
        require_plan(provider)
        result = codex_request("account/rateLimits/read")
        buckets = result.get("rateLimitsByLimitId") or {"codex": result.get("rateLimits", {})}
        lines = ["ChatGPT oturumu doğrulandı"]
        for name, bucket in buckets.items():
            lines.append(bucket.get("limitName") or name)
            for key in ("primary", "secondary"):
                window = bucket.get(key)
                if window and window.get("usedPercent") is not None:
                    minutes = window.get("windowDurationMins", "?")
                    period = {300: "5 saat", 10080: "Haftalık"}.get(minutes, f"{minutes} dk")
                    used = window["usedPercent"]
                    lines.append(f"  {period} kullanılan %{used:g} · {reset_label(window.get('resetsAt'))}")
        if not any(line.startswith("  ") for line in lines):
            lines.append("Kota yüzdesi sunucu tarafından bildirilmedi.")
        return "\n".join(lines)
    account = claude_account()
    plan = account.get("subscriptionType") or "bildirilmedi"
    if account.get("loggedIn"):
        return f"Claude Code oturumu açık · Plan: {plan}"
    return "Claude Code oturumu açık değil · Desteklenen abonelikle etkinleştirilebilir."
