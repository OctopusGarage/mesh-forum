#!/usr/bin/env python3
"""Verify Mesh Forum's native accessibility navigation without activating it."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

APP = "mesh-forum-desktop"


def desktop(*args, value=None):
    result = subprocess.run(
        ["agent-desktop", *args], check=False, capture_output=True, text=True, input=value, timeout=10
    )
    return json.loads(result.stdout)


def foreground_pid():
    return subprocess.check_output(
        ["swift", "-e", "import AppKit; print(NSWorkspace.shared.frontmostApplication?.processIdentifier ?? -1)"],
        text=True,
        timeout=10,
    ).strip()


def walk(node):
    yield node
    for child in node.get("children", []):
        yield from walk(child)


def wait_for(name, process, *, role=None, field="name"):
    deadline = time.monotonic() + 15
    last = []
    while process.poll() is None and time.monotonic() < deadline:
        result = desktop("snapshot", "--app", APP, "--max-depth", "16")
        nodes = list(walk(result.get("data", {}).get("tree", {})))
        last = [(node.get("role"), node.get("name")) for node in nodes if node.get("name")]
        for node in nodes:
            actual = node.get(field)
            if field == "value" and isinstance(actual, str):
                actual = actual.rstrip("\n")
            if (role is None or node.get("role") == role) and actual == name:
                return node
        time.sleep(0.2)
    raise RuntimeError(f"Missing {name!r} ({role or field}) in the background window: {last}")


def wait_until_hidden(name, process):
    deadline = time.monotonic() + 10
    while process.poll() is None and time.monotonic() < deadline:
        result = desktop("snapshot", "--app", APP, "--max-depth", "16")
        tree = result.get("data", {}).get("tree", {})
        if tree and not any(node.get("name") == name for node in walk(tree)):
            return
        time.sleep(0.2)
    raise RuntimeError(f"Still visible after correcting input: {name!r}")


def click(name, process, *, role="button"):
    button = wait_for(name, process, role=role)
    result = desktop("click", button["ref_id"])
    if not result.get("ok"):
        raise RuntimeError(f"Background click failed for {name!r}: {result.get('error')}")


def fill(name, value, process):
    field = wait_for(name, process, role="textfield")
    result = desktop("set-value", field["ref_id"], "--stdin", value=value)
    error = result.get("error", {})
    if not result.get("ok") and error.get("disposition", {}).get("delivery") != "delivered_unverified":
        raise RuntimeError(f"Could not fill {name!r}: {error.get('code', 'unknown error')}")
    if name != "Password":
        wait_for(value, process, role="textfield", field="value")


def check_case(label, process):
    if foreground_pid() == str(process.pid):
        raise RuntimeError(f"Mesh Forum became the foreground application during {label}")
    print(f"PASS: {label}", flush=True)


def stop(process):
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=5)


def main(executable):
    inventory = desktop("list-apps", "--app", APP)
    if not inventory.get("ok") or inventory["data"]["apps"]:
        raise RuntimeError("The test requires an unused mesh-forum-desktop process name")

    with tempfile.TemporaryDirectory(prefix="mesh-forum-background-") as directory:
        env = os.environ.copy()
        env.pop("MESH_FORUM_CAPTURE_DIR", None)
        if capture := env.get("MESH_FORUM_EVAL_CAPTURE_DIR"):
            folder = Path(capture)
            folder.mkdir(parents=True, exist_ok=True)
            env["MESH_FORUM_CAPTURE_DIR"] = str(folder / ("narrow-dark" if env.get("MESH_FORUM_TEST_NARROW") else "wide"))
        launch_env = {
            **env,
            "MESH_FORUM_TEST_BACKGROUND": "1",
            "MESH_FORUM_DATA": directory,
            "MESH_FORUM_LISTEN": "127.0.0.1:0",
            "MESH_FORUM_TEST_LANGUAGES": "fr-FR,de-DE",
        }
        binary = [str(Path(executable).resolve())]
        app = subprocess.Popen(binary, env=launch_env)
        try:
            wait_for("No nearby posts yet. Updates appear as devices are discovered.", app)
            click("Settings", app)
            wait_for("App language · System", app, role="switch")
            click("Done", app)
            check_case("unsupported system languages fall back to English", app)
            click("Account", app)
            wait_for("Create account", app, role="button")
            click("Restore from backup", app)
            wait_for("Choose backup file", app, role="button")
            click("Back to account", app)
            wait_for("Create account", app, role="button")
            check_case("guest navigation and account recovery entry", app)

            click("Devices", app)
            wait_for("Nearby devices", app)
            click("Pause sharing", app)
            wait_for("Resume sharing", app, role="button")
            click("Resume sharing", app)
            wait_for("Pause sharing", app, role="button")
            click("Storage", app)
            wait_for("Automatic cleanup", app)
            wait_for("Offline bookmarks", app)
            for label in ("Post count", "Size (MiB)", "Idle days"):
                wait_for(label, app, role="textfield")
            check_case("discovery, reversible sharing control and cache settings", app)

            click("New post", app)
            click("Publish", app)
            wait_for("Enter a post title", app)
            wait_for("Enter the post body", app)
            fill("Post title", "后台验收帖子", app)
            wait_until_hidden("Enter a post title", app)
            click("Publish", app)
            wait_for("Enter the post body", app)
            fill("Write your post", "后台验收正文", app)
            wait_until_hidden("Enter the post body", app)
            click("Settings", app)
            click("Dark" if env.get("MESH_FORUM_TEST_DARK") else "Light", app, role="switch")
            click("Simplified Chinese", app, role="switch")
            wait_for("外观与语言", app)
            click("完成", app)
            wait_for("后台验收正文", app, role="textfield", field="value")
            click("设置", app)
            click("English", app, role="switch")
            click("Done", app)
            wait_for("后台验收帖子", app, role="textfield", field="value")
            check_case("live language changes preserve draft title and body", app)
            click("Preview", app)
            wait_for("后台验收正文", app, field="value")
            click("Write", app)
            wait_for("后台验收正文", app, field="value")
            click("Publish", app)
            wait_for("Back to draft", app, role="button")
            click("Back to draft", app)
            wait_for("后台验收正文", app, field="value")
            check_case("draft validation, preview and guest publish gate", app)

            click("Publish", app)
            fill("Display name", "验收用户", app)
            fill("Password", "forum-evaluation-fixture-password", app)
            click("Create account", app)
            wait_for("后台验收正文", app, field="value")
            click("Publish", app)
            wait_for("Published on this device", app)
            wait_for("后台验收帖子", app, role="statictext")
            click("Edit", app)
            fill("Write your post", "后台验收正文修订", app)
            click("Publish", app)
            wait_for("后台验收正文修订", app, field="value")
            check_case("account creation, signed publish and edit", app)

            click("Find posts", app)
            wait_for("Searches only posts and cache on this device.", app)
            fill("Search title, author, or body", "no matching post fixture", app)
            wait_for("No matching posts on this device.", app)
            fill("Search title, author, or body", "后台验收正文修订", app)
            click("后台验收帖子 · My posts", app)
            wait_for("后台验收正文修订", app, field="value")
            wait_for("Available offline", app)
            check_case("English local search opens a Chinese post without changing the text", app)

            stop(app)
            app = subprocess.Popen(binary, env=launch_env)
            wait_for("New post", app, role="button")
            click("Settings", app)
            wait_for("Appearance and language", app)
            check_case("English preference survives a restart", app)

            stop(app)
            system_profile = Path(directory) / "system-chinese"
            app = subprocess.Popen(binary, env={
                **launch_env,
                "MESH_FORUM_DATA": str(system_profile),
                "MESH_FORUM_TEST_LANGUAGES": "fr-FR,zh-Hans-CN,en-US",
            })
            wait_for("写帖子", app, role="button")
            check_case("system mode chooses the first supported language", app)
        finally:
            stop(app)
    print("PASS: Background desktop acceptance. Mesh Forum stayed in the background at checkpoints.")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "target/debug/mesh-forum-desktop")
