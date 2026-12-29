"""Unit & contract tests for the mise-design CLI (clig.dev + cli-creator)."""

from __future__ import annotations

import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "mdsg"
REPO_ROOT = SCRIPT.parents[3]


def run_cli(
    *args: str,
    cwd: pathlib.Path | str | None = None,
    env: dict[str, str] | None = None,
):
    merged_env = os.environ.copy()
    if env:
        merged_env.update(env)
    work_dir = tempfile.gettempdir() if cwd is None else cwd
    return subprocess.run(
        [sys.executable, str(SCRIPT), *args],
        cwd=str(work_dir),
        env=merged_env,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )


class MiseDesignCliTests(unittest.TestCase):
    def test_help_and_version_work_from_tmp(self) -> None:
        r_empty = run_cli()
        self.assertEqual(r_empty.returncode, 0)
        self.assertIn("mdsg", r_empty.stdout)

        r_help = run_cli("--help")
        self.assertEqual(r_help.returncode, 0)
        self.assertIn("screenshots", r_help.stdout)

        r_ver = run_cli("--version")
        self.assertEqual(r_ver.returncode, 0)
        self.assertIn("0.3.0", r_ver.stdout)

    def test_doctor_json_succeeds_without_auth_and_keeps_stdout_clean(self) -> None:
        r = run_cli("doctor", "--json")
        self.assertEqual(r.returncode, 0)
        payload = json.loads(r.stdout)
        self.assertTrue(payload["ok"])
        self.assertEqual(payload["data"]["mode"], "offline")
        self.assertFalse(payload["data"]["auth_required"])
        self.assertTrue(payload["data"]["ready"])

    def test_tokens_list_and_exact_get_and_not_found_exit_code(self) -> None:
        r_list = run_cli("--json", "tokens", "list", "--category", "space", "--limit", "3")
        self.assertEqual(r_list.returncode, 0)
        data = json.loads(r_list.stdout)["data"]
        self.assertEqual(data["returned"], 3)

        r_get = run_cli("--json", "tokens", "get", "Typography::DISPLAY")
        self.assertEqual(r_get.returncode, 0)
        self.assertEqual(json.loads(r_get.stdout)["data"]["token"]["category"], "typography")

        r_missing = run_cli("--json", "tokens", "get", "Space::NONEXISTENT")
        self.assertEqual(r_missing.returncode, 4)
        err = json.loads(r_missing.stdout)["error"]
        self.assertEqual(err["code"], "token_not_found")
        self.assertIn("suggestion", err)

    def test_screens_list_and_audit_run(self) -> None:
        r_screens = run_cli("--json", "screens", "list")
        self.assertEqual(r_screens.returncode, 0)
        self.assertEqual(json.loads(r_screens.stdout)["data"]["count"], 5)

        r_audit = run_cli("--json", "audit", "run")
        self.assertEqual(r_audit.returncode, 0)
        self.assertEqual(json.loads(r_audit.stdout)["data"]["violation_count"], 0)

    def test_screenshots_dry_run_and_raw_escape_hatch_safety(self) -> None:
        r_dry = run_cli("--json", "screenshots", "render", "--viewport", "mobile", "--dry-run")
        self.assertEqual(r_dry.returncode, 0)
        self.assertTrue(json.loads(r_dry.stdout)["data"]["dry_run"])

        r_bad_raw = run_cli("--json", "raw", "run", "publish")
        self.assertEqual(r_bad_raw.returncode, 2)
        self.assertEqual(json.loads(r_bad_raw.stdout)["error"]["code"], "disallowed_raw_command")

    def test_no_color_disables_ansi_in_human_output(self) -> None:
        r = run_cli("doctor", env={"NO_COLOR": "1"})
        self.assertEqual(r.returncode, 0)
        self.assertNotIn("\033[", r.stdout)


if __name__ == "__main__":
    unittest.main()
