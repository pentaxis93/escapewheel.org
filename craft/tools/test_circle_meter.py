#!/usr/bin/env python3
"""Tests of circle-meter, against a stand-in for agy that answers /usage
from a plan of answers, one per read. Run from anywhere:
python3 craft/tools/test_circle_meter.py. Python 3's standard library alone."""

import contextlib
import datetime
import importlib.machinery
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import textwrap
import time
import unittest
import unittest.mock

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.path.join(HERE, "circle-meter")

# The stand-in agy: each run answers with the next of the plan's answers:
# an object printed as JSON; "hang", which prints an error and waits, as agy
# does without a sign-in; "detach", which also leaves a child of its own
# session holding its output; or "raw:" and the text to print.
FAKE_AGY = textwrap.dedent("""\
    #!/usr/bin/env python3
    import json, os, sys, time
    assert sys.argv[1:] == ["--output-format", "json", "--log-file", "/dev/null", "-p", "/usage"], sys.argv
    assert os.environ.get("AGY_CLI_FORCE_FILE_TOKEN_STORAGE") == "true"
    plan = os.environ["FAKE_AGY_PLAN"]
    with open(plan) as f:
        answers = json.load(f)
    count = plan + ".count"
    n = int(open(count).read()) if os.path.exists(count) else 0
    open(count, "w").write(str(n + 1))
    answer = answers[min(n, len(answers) - 1)]
    if answer == "detach":
        import subprocess
        subprocess.Popen([sys.executable, "-c", "import time; time.sleep(30)"],
                         start_new_session=True)
        answer = "hang"
    if isinstance(answer, str) and answer.startswith("raw:"):
        print(answer[4:])
        sys.exit(0)
    if answer == "hang":
        print(json.dumps({"status": "ERROR", "error": "authentication failed or timed out"}), flush=True)
        time.sleep(60)
    print(json.dumps(answer))
    """)


def later(**delta):
    """A reset time that far from now, as /usage gives it."""
    return (datetime.datetime.now(datetime.timezone.utc)
            + datetime.timedelta(**delta)).strftime("%Y-%m-%dT%H:%M:%SZ")


WEEK, FIVE, OTHER_WEEK = later(days=3), later(hours=3), later(days=6)


def usage(gemini_week, gemini_5h, other_week=0.5, other_5h=1.0,
          gemini_5h_reset=FIVE, other_5h_reset="1970-01-01T00:00:00Z"):
    """An answer of /usage with the given remaining fractions."""
    def bucket(id_, window, remaining, reset):
        return {"id": id_, "window": window, "remaining_fraction": remaining,
                "reset_time": reset}
    return {
        "conversation_id": "", "status": "SUCCESS", "response": "",
        "command": {"name": "usage", "data": {"groups": [
            {"name": "Gemini Models", "buckets": [
                bucket("gemini-weekly", "weekly", gemini_week, WEEK),
                bucket("gemini-5h", "5h", gemini_5h, gemini_5h_reset)]},
            {"name": "Claude and GPT models", "buckets": [
                bucket("3p-weekly", "weekly", other_week, OTHER_WEEK),
                bucket("3p-5h", "5h", other_5h, other_5h_reset)]},
        ]}},
    }


def load():
    loader = importlib.machinery.SourceFileLoader("circle_meter", TOOL)
    spec = importlib.util.spec_from_loader("circle_meter", loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


class Meter(unittest.TestCase):

    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        d = self.dir.name
        self.agy = os.path.join(d, "agy")
        with open(self.agy, "w") as f:
            f.write(FAKE_AGY)
        os.chmod(self.agy, 0o755)
        self.home = os.path.join(d, "agy-home")
        os.makedirs(self.home)
        with open(os.path.join(self.home, "antigravity-oauth-token"), "w") as f:
            f.write("{}")
        self.settings({"model": "Gemini Carbon (High)"})
        self.log = os.path.join(d, "workings", "1-strength-3", "circles.md")
        os.makedirs(os.path.dirname(self.log))
        with open(self.log, "w") as f:
            f.write("# Circles\n\n## 2026-12-19T09:43Z\n\n- For: an interview\n"
                    "- Waits: nothing\n- Craft: 8545b08c\n")
        self.env = {
            "CIRCLE_METER_AGY": self.agy,
            "CIRCLE_METER_AGY_HOME": self.home,
            "CIRCLE_METER_STATE": os.path.join(d, "git", "circle-meter", "open.json"),
            "CIRCLE_METER_TIMEOUT": "2",
        }

    def settings(self, settings):
        with open(os.path.join(self.home, "settings.json"), "w") as f:
            json.dump(settings, f)

    def plan(self, *answers):
        plan = os.path.join(self.dir.name, f"plan-{len(os.listdir(self.dir.name))}.json")
        with open(plan, "w") as f:
            json.dump(list(answers), f)
        return plan

    def run_tool(self, plan, *args):
        env = dict(os.environ, FAKE_AGY_PLAN=plan, **self.env)
        return subprocess.run([sys.executable, TOOL, *args], env=env,
                              capture_output=True, text=True, timeout=60)

    def entry(self):
        with open(self.log) as f:
            return f.read().split("## 2026-12-19T09:43Z\n", 1)[1]

    def test_a_circle_logs_both_readings_its_cost_and_its_model(self):
        # The opening's reads meet both snapshots, 0.6 points apart; the
        # reading keeps the lower used.
        opened = self.run_tool(self.plan(usage(0.272, 0.95), usage(0.278, 0.95), usage(0.272, 0.95)), "open")
        self.assertEqual(opened.returncode, 0, opened.stderr)
        self.assertIn("Gemini weekly 72.2% used", opened.stdout)
        closed = self.run_tool(self.plan(usage(0.12, 0.34)), "close", self.log)
        self.assertEqual(closed.returncode, 0, closed.stderr)
        self.assertEqual(self.entry().split("- Craft: 8545b08c\n")[1].splitlines(), [
            "- Model: Gemini Carbon (High)",
            closed.stdout.splitlines()[1],
            closed.stdout.splitlines()[2],
            "- Quota cost: Gemini weekly 15.8 points; Gemini 5h 61.0 points; "
            "Claude and GPT weekly 0.0 points; Claude and GPT 5h 0.0 points",
        ])
        self.assertRegex(closed.stdout.splitlines()[1],
                         r"^- Quota open: \d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ; "
                         rf"Gemini weekly 72.2% used, resets {WEEK[:16]}Z; "
                         rf"Gemini 5h 5.0% used, resets {FIVE[:16]}Z; "
                         rf"Claude and GPT weekly 50.0% used, resets {OTHER_WEEK[:16]}Z; "
                         r"Claude and GPT 5h 0.0% used, not begun$")
        self.assertIn("Gemini weekly 88.0% used", closed.stdout.splitlines()[2])
        self.assertFalse(os.path.exists(self.env["CIRCLE_METER_STATE"]))
        # A second closing adds nothing to an entry that holds its quota.
        again = self.run_tool(self.plan(usage(0.12, 0.34)), "close", self.log)
        self.assertIn("already holds its quota", again.stdout)
        self.assertEqual(self.entry().count("- Quota cost:"), 1)

        listed = self.run_tool(self.plan(usage(0.1, 0.1)), "list",
                               os.path.join(self.dir.name, "workings"))
        self.assertEqual(listed.stdout.splitlines()[2],
                         "| 2026-12-19T09:43Z | 1-strength-3 | Gemini Carbon (High) "
                         "| 15.8 | 61.0 | 0.0 | 0.0 |")
        records = json.loads(self.run_tool(self.plan(usage(0.1, 0.1)), "list", "--json",
                                           os.path.dirname(self.log)).stdout)
        self.assertEqual(len(records), 1)
        self.assertEqual(records[0]["open"]["windows"]["Gemini weekly"],
                         {"used": 72.2, "reset": WEEK[:16] + "Z"})
        self.assertEqual(records[0]["cost"]["Gemini 5h"], {"points": 61.0, "at_least": False})

    def test_an_orchestrator_is_logged_with_its_planner_and_executor(self):
        self.settings({"model": "Orchestrator (Neon)"})
        self.run_tool(self.plan(usage(0.5, 0.9)), "open")
        self.settings({"model": "Orchestrator (Carbon)", "orchestrator": {
            "planner": "Gemini 4 Carbon (High)", "executor": "Gemini 4 Hydrogen (Medium)"}})
        closed = self.run_tool(self.plan(usage(0.5, 0.9)), "close", self.log)
        self.assertEqual(closed.stdout.splitlines()[0],
                         "- Model: Orchestrator (Neon), planner agy's default, executor "
                         "agy's default at the opening; Orchestrator (Carbon), planner "
                         "Gemini 4 Carbon (High), executor Gemini 4 Hydrogen (Medium) at the closing")

    def test_a_failed_reading_is_missing_with_its_reason_and_stops_nothing(self):
        opened = self.run_tool(self.plan({"status": "ERROR", "error": "quota service unavailable"}), "open")
        self.assertEqual(opened.returncode, 0)
        self.assertIn("- Quota open: missing (agy answered ERROR: quota service unavailable)",
                      opened.stdout)
        closed = self.run_tool(self.plan(usage(0.5, 0.9)), "close", self.log)
        self.assertEqual(closed.returncode, 0)
        self.assertIn("- Quota open: missing (agy answered ERROR: quota service unavailable)",
                      self.entry())
        self.assertIn("- Quota cost: unknown (the opening reading is missing)", self.entry())
        self.assertIn("| unknown | unknown | unknown | unknown |",
                      self.run_tool(self.plan("hang"), "list", self.log).stdout)

    def test_a_read_that_hangs_times_out_and_is_missing(self):
        closed = self.run_tool(self.plan("hang"), "close", self.log)
        self.assertEqual(closed.returncode, 0)
        self.assertIn("- Quota open: missing (no opening reading was kept)", self.entry())
        self.assertIn("- Quota close: missing (agy timed out after 2s: agy answered ERROR: "
                      "authentication failed or timed out)", self.entry())
        self.assertIn("- Quota cost: unknown (no opening reading)", self.entry())

    def test_without_a_sign_in_nothing_is_run(self):
        os.remove(os.path.join(self.home, "antigravity-oauth-token"))
        plan = self.plan(usage(0.5, 0.9))
        opened = self.run_tool(plan, "open")
        self.assertIn("- Quota open: missing (no stored Antigravity sign-in)", opened.stdout)
        self.assertFalse(os.path.exists(plan + ".count"))

    def test_one_good_read_of_three_is_a_reading(self):
        opened = self.run_tool(self.plan({"status": "ERROR", "error": "x"}, usage(0.5, 0.9)), "open")
        self.assertIn("Gemini weekly 50.0% used", opened.stdout)

    def test_a_window_reset_between_the_readings_gives_a_least_cost(self):
        self.run_tool(self.plan(usage(0.5, 0.4)), "open")
        closed = self.run_tool(self.plan(usage(0.4, 0.9, gemini_5h_reset=later(hours=8),
                                               other_5h=0.8, other_5h_reset=later(hours=4))),
                               "close", self.log)
        self.assertIn("- Quota cost: Gemini weekly 10.0 points; Gemini 5h at least 10.0 points "
                      f"(reset at {FIVE[:16]}Z); Claude and GPT weekly 0.0 points; "
                      "Claude and GPT 5h 20.0 points", closed.stdout)

    def test_the_cost_of_a_window_across_its_reset(self):
        meter = load()

        def reading(at, used, reset):
            return {"at": at, "windows": {"Gemini 5h": {"used": used, "reset": reset}}}

        def cost(a, b):
            return meter.cost_line(a, b).split("; ")[1]

        # The closing's snapshot still shows the window that reset: its use
        # since the opening is a least cost.
        self.assertEqual(cost(reading("2026-12-19T10:00:00Z", 80.0, "2026-12-19T12:00:00Z"),
                              reading("2026-12-19T12:01:00Z", 81.0, "2026-12-19T12:00:00Z")),
                         "Gemini 5h at least 1.0 points (reset at 2026-12-19T12:00Z)")
        # A window not begun at either end, in a circle longer than the
        # window, may have come and gone between.
        self.assertEqual(cost(reading("2026-12-19T05:00:00Z", 0.0, None),
                              reading("2026-12-19T12:00:00Z", 0.0, None)),
                         "Gemini 5h at least 0.0 points")
        # A window that began during the circle costs what it shows.
        self.assertEqual(cost(reading("2026-12-19T10:00:00Z", 0.0, None),
                              reading("2026-12-19T11:00:00Z", 7.0, "2026-12-19T15:30:00Z")),
                         "Gemini 5h 7.0 points")
        # A window used at both ends of one window costs the difference.
        self.assertEqual(cost(reading("2026-12-19T10:00:00Z", 20.0, "2026-12-19T15:30:00Z"),
                              reading("2026-12-19T11:00:00Z", 27.5, "2026-12-19T15:30:30Z")),
                         "Gemini 5h 7.5 points")

    def test_a_reading_keeps_the_newer_window(self):
        meter = load()
        at = meter.parse_time("2026-12-19T12:01:00Z")
        stale = {"used": 0.6, "reset": "2026-12-19T12:00:00Z"}
        fresh = {"used": 2.0, "reset": "2026-12-19T17:01:00Z"}
        idle = {"used": 0.0, "reset": None}
        self.assertTrue(meter.newer(fresh, stale, at))
        self.assertFalse(meter.newer(stale, fresh, at))
        self.assertTrue(meter.newer(idle, stale, at))
        self.assertTrue(meter.newer(fresh, idle, at))
        self.assertTrue(meter.newer({"used": 1.4, "reset": "2026-12-19T17:01:20Z"}, fresh, at))

    def test_an_answer_that_cannot_be_read_is_missing(self):
        for answer, reason in (("raw:[]", "agy's answer is not an object"),
                               ("raw:", "agy gave no JSON answer"),
                               ({"status": "SUCCESS", "command": {"data": {"groups": "x"}}},
                                "agy's answer could not be read: AttributeError")):
            opened = self.run_tool(self.plan(answer), "open")
            self.assertEqual(opened.returncode, 0, opened.stderr)
            self.assertIn(f"- Quota open: missing ({reason})", opened.stdout)
        answer = usage(0.5, 0.9)
        answer["command"]["data"]["groups"][1]["buckets"][1]["reset_time"] = None
        del answer["command"]["data"]["groups"][1]["buckets"][0]
        opened = self.run_tool(self.plan(answer), "open")
        self.assertIn("; Claude and GPT weekly missing; Claude and GPT 5h 0.0% used, not begun",
                      opened.stdout)

    def test_a_read_whose_child_holds_its_output_still_times_out(self):
        started = time.monotonic()
        opened = self.run_tool(self.plan("detach"), "open")
        self.assertLess(time.monotonic() - started, 20)
        self.assertIn("missing (agy timed out after 2s", opened.stdout)

    def test_an_unwritable_log_gets_the_lines_printed(self):
        os.chmod(self.log, 0o444)
        closed = self.run_tool(self.plan(usage(0.5, 0.9)), "close", self.log)
        self.assertEqual(closed.returncode, 1)
        self.assertIn("since it cannot be written", closed.stdout)
        self.assertIn("- Quota close: ", closed.stdout)

    def test_an_earlier_opening_reading_is_set_aside_even_where_the_read_fails(self):
        self.run_tool(self.plan(usage(0.5, 0.9)), "open")
        opened = self.run_tool(self.plan({"status": "ERROR", "error": "down"}), "open")
        self.assertIn("set aside an opening reading", opened.stdout)
        closed = self.run_tool(self.plan(usage(0.5, 0.9)), "close", self.log)
        self.assertIn("- Quota open: missing (agy answered ERROR: down)", closed.stdout)

    def test_a_read_that_hangs_is_not_tried_again(self):
        plan = self.plan("hang", usage(0.5, 0.9))
        self.run_tool(plan, "open")
        with open(plan + ".count") as f:
            self.assertEqual(f.read(), "1")

    def test_a_log_without_an_entry_gets_the_lines_printed(self):
        with open(self.log, "w") as f:
            f.write("")
        closed = self.run_tool(self.plan(usage(0.5, 0.9)), "close", self.log)
        self.assertEqual(closed.returncode, 1)
        self.assertIn("since it holds no entry; add these lines", closed.stdout)
        self.assertIn("- Quota close: ", closed.stdout)

    def test_the_kept_reading_lives_in_the_git_directory(self):
        meter = load()
        repo = os.path.join(self.dir.name, "repo")
        subprocess.run(["git", "init", "-q", repo], check=True)
        cwd = os.getcwd()
        os.chdir(repo)
        try:
            with unittest.mock.patch.dict(os.environ, {"CIRCLE_METER_STATE": ""}):
                self.assertEqual(meter.state_path(),
                                 os.path.join(os.path.realpath(repo), ".git", "circle-meter", "open.json"))
        finally:
            os.chdir(cwd)

    def test_a_sample_reading(self):
        """Prints a sample of what a circle's entry gains, for the record."""
        self.run_tool(self.plan(usage(0.272, 0.95)), "open")
        closed = self.run_tool(self.plan(usage(0.12, 0.34)), "close", self.log)
        if os.environ.get("CIRCLE_METER_SAMPLE"):
            with contextlib.redirect_stdout(sys.stderr):
                print("\n" + closed.stdout)
        self.assertEqual(len(closed.stdout.splitlines()), 4)


if __name__ == "__main__":
    unittest.main()
