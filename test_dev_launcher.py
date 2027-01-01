"""Check the dev launcher without opening a window or touching a classroom."""

import os
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

from src import xc


class LauncherTest(unittest.TestCase):
    def launch(self, *args, **env):
        with (
            patch.dict(os.environ, env, clear=True),
            patch.object(sys, "argv", ["dev", *args]),
            patch.object(xc.subprocess, "call", return_value=0) as run,
        ):
            self.assertEqual(xc.main(), 0)
            self.assertEqual(dict(os.environ), env)
        call = run.call_args
        self.assertEqual(call.kwargs["cwd"], Path(__file__).resolve().parent / "desktop")
        return call.args[0], call.kwargs["env"]

    def test_shared_classroom_by_default(self):
        for args in ((), ("--cpu",)):
            command, env = self.launch(*args, HOME="test-home")
            self.assertEqual(env, {"HOME": "test-home"})
            self.assertEqual(command, [
                "cargo", "run", "--locked", "--release", "--", "--windowed", *args,
            ])

    def test_explicit_preview_and_environment_opt_in(self):
        command, env = self.launch("--preview", "--cpu")
        self.assertNotIn("--preview", command)
        self.assertEqual(command[-1], "--cpu")
        self.assertEqual(env["WORD_ARMY_TEST"], "1")
        _, env = self.launch(WORD_ARMY_TEST="1")
        self.assertEqual(env["WORD_ARMY_TEST"], "1")

    def test_tooling_is_isolated_and_receives_its_arguments(self):
        for args in (("--scene", "ready"), ("--snap", "view.png"), ("--script", "click.json")):
            command, env = self.launch(*args)
            self.assertIn("rune/tooling", command)
            self.assertEqual(command[-len(args):], list(args))
            self.assertEqual(env["WORD_ARMY_TEST"], "1")
