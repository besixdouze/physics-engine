"""Builds the native library, puts it into the Unity package and runs the package's tests in the
Unity editor without a window (docs/phases/phase-05/PLAN.md section 9).

    python integrations/unity/run_tests.py
    python integrations/unity/run_tests.py --platform EditMode
    python integrations/unity/run_tests.py --unity "C:/path/to/Unity.exe"

The editor version is the one the test project names (TestProject/ProjectSettings/ProjectVersion.txt).
Nothing is installed. The project must not be open in an editor at the same time.

Exit code 0 only if every test of the package ran and passed. Unity's own exit code is not
enough: it is 0 also when no test was run at all, or when tests were skipped. So the tests in the
results file are counted and compared with the tests in the source files.

The gate runs this script and reads its output (D-049). So it also prints the lines that
`cargo test` prints, one for each test and one for each platform:

    test PlayMode::TiltedSpinTests::AT_05_01_... ... ok
    test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

`ignored` is every test that Unity did not carry out or that came to no result: skipped, ignored,
explicit, inconclusive. `filtered out` is every test that the source has and the results do not.
The gate is RED on either, and on a failed test through the exit code.

Files it writes, all ignored by git: target/unity/ (results and logs), the library under the
package's Plugins folder, and what Unity makes in the test project.
"""

import argparse
import collections
import pathlib
import re
import shutil
import subprocess
import sys
import xml.etree.ElementTree as ElementTree

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
PACKAGE = HERE / "com.physics-engine.unity"
PROJECT = HERE / "TestProject"
OUT = ROOT / "target" / "unity"
TESTS = {"EditMode": PACKAGE / "Tests" / "Editor", "PlayMode": PACKAGE / "Tests" / "Runtime"}
# Longer than any run so far by far; a hang must end.
TIME_LIMIT_SECONDS = 1500
# What makes a method a test, with or without other attributes in the same brackets.
TEST_ATTRIBUTE = re.compile(
    r"[\[,]\s*(?:[\w.]+\.)?(?:Unity)?(?:Test|TestCase|TestCaseSource|Theory)(?:Attribute)?\s*(?=[\](,])")
NESTING = re.compile(r"\bclass\s+(\w+)|([{}])")
METHOD = re.compile(r"\bpublic\s+(?:(?:static|async|virtual|override|new|unsafe)\s+)*"
                    r"[\w.<>\[\]]+\s+(\w+)\s*\(")
# Comments, and strings and characters so that a brace or a bracket in one counts for nothing.
NOT_CODE = re.compile(r"//[^\n]*|/\*.*?\*/|@\"(?:[^\"]|\"\")*\"|\"(?:\\.|[^\"\\\n])*\"|'(?:\\.|[^'\\\n])+'",
                      re.DOTALL)


def find_unity():
    text = (PROJECT / "ProjectSettings" / "ProjectVersion.txt").read_text(encoding="utf-8")
    version = re.search(r"m_EditorVersion: (\S+)", text).group(1)
    return pathlib.Path("C:/Program Files/Unity/Hub/Editor") / version / "Editor" / "Unity.exe"


def build_library():
    command = ["cargo", "build", "--release", "--locked", "-p", "phys_ffi"]
    print("$", " ".join(command), flush=True)
    subprocess.run(command, cwd=ROOT, check=True)
    place = PACKAGE / "Plugins" / "x86_64"
    place.mkdir(parents=True, exist_ok=True)
    shutil.copy2(ROOT / "target" / "release" / "phys_ffi.dll", place / "phys_ffi.dll")


def class_around(text, position):
    """The name of the innermost class that is open at this place."""
    depth, waiting, open_classes = 0, None, []
    for found in NESTING.finditer(text, 0, position):
        if found.group(1):
            waiting = found.group(1)
        elif found.group(2) == "{":
            depth += 1
            if waiting:
                open_classes.append((waiting, depth))
                waiting = None
        else:
            if open_classes and open_classes[-1][1] == depth:
                open_classes.pop()
            depth -= 1
    return open_classes[-1][0] if open_classes else "no_class"


def tests_in_source(folder):
    """Every test the source files have, as Class::Method: the public method after a test
    attribute, in whatever company that attribute is ([Test, Explicit], [Test] [Ignore("...")]).
    A test that a switch of the compiler leaves out is here too, so it counts as not run."""
    found = set()
    for file in sorted(folder.rglob("*.cs")):
        text = NOT_CODE.sub(" ", file.read_text(encoding="utf-8"))
        for attribute in TEST_ATTRIBUTE.finditer(text):
            method = METHOD.search(text, attribute.end())
            name = method.group(1) if method else "a_test_without_a_public_method"
            found.add(f"{class_around(text, attribute.start())}::{name}")
    return sorted(found)


def state_of(case):
    """ok, FAILED or ignored, the words of `cargo test`. Anything unknown is a failure."""
    result = case.get("result")
    if result == "Passed":
        # A test that ends itself with Assert.Pass has a reason; one that ran to its end has none.
        return "FAILED" if case.find("./reason") is not None else "ok"
    if result in ("Skipped", "Inconclusive"):
        return "ignored"
    return "FAILED"


def report(platform, states, not_run):
    """The lines the gate reads, and whether all is well."""
    count = collections.Counter(states.values())
    for name, state in sorted(states.items()):
        print(f"test {platform}::{name} ... {state}")
    for name in not_run:
        print(f"{platform}: in the source and not in the results: {name}")
    good = bool(states) and not not_run and count["ok"] == len(states)
    print(f"test result: {'ok' if good else 'FAILED'}. {count['ok']} passed; {count['FAILED']} failed; "
          f"{count['ignored']} ignored; 0 measured; {len(not_run)} filtered out", flush=True)
    return good


def run(unity, platform):
    OUT.mkdir(parents=True, exist_ok=True)
    results, log = OUT / f"{platform}.xml", OUT / f"{platform}.log"
    results.unlink(missing_ok=True)
    wanted = tests_in_source(TESTS[platform])
    # No -quit: with it the test framework does not run (its own message says so).
    command = [str(unity), "-batchmode", "-nographics", "-projectPath", str(PROJECT), "-runTests",
               "-testPlatform", platform, "-testResults", str(results), "-logFile", str(log)]
    print("$", " ".join(command), flush=True)
    try:
        code = subprocess.run(command, timeout=TIME_LIMIT_SECONDS).returncode
    except subprocess.TimeoutExpired:
        code = f"none: stopped after {TIME_LIMIT_SECONDS} s"
    print(f"{platform}: Unity's exit code is {code}; the log is {log}")
    if not results.exists():
        print(f"{platform}: there is no results file. The editor ended early, or the code does not "
              "compile, or the project is open in an editor. The log says which.")
        return report(platform, {}, wanted)
    # One test can have several cases. The worst of them is the test's.
    order = ["ok", "ignored", "FAILED"]
    states = {}
    for case in ElementTree.parse(results).getroot().iter("test-case"):
        inside = re.split(r"[.+]", case.get("classname") or "")[-1]
        name = f"{inside}::{case.get('methodname')}"
        state = state_of(case)
        if name not in wanted:
            print(f"{platform}: in the results and not in the source: {name}")
            state = "FAILED"
        if state != "ok":
            message = case.find("./failure/message")
            if message is None:
                message = case.find("./reason/message")
            text = (message.text or "").strip() if message is not None else ""
            label = case.get("label") or ""
            print(f"  {case.get('result')} {label} {case.get('name')}: {text.splitlines()[0] if text else ''}")
        states[name] = max(states.get(name, "ok"), state, key=order.index)
    good = report(platform, states, [name for name in wanted if name not in states])
    return good and code == 0


def main():
    parser = argparse.ArgumentParser(description="Runs the Unity tests of the package.")
    parser.add_argument("--unity", type=pathlib.Path, help="the editor's Unity.exe")
    parser.add_argument("--platform", choices=sorted(TESTS), help="one of the two; both without it")
    options = parser.parse_args()
    unity = options.unity or find_unity()
    platforms = [options.platform] if options.platform else sorted(TESTS)
    if not unity.exists():
        print(f"FAILED: there is no editor at {unity}")
        for platform in platforms:
            report(platform, {}, tests_in_source(TESTS[platform]))
        return 1
    print(f"editor: {unity}")
    build_library()
    good = [run(unity, platform) for platform in platforms]
    print("UNITY TESTS: " + ("PASSED" if all(good) else "FAILED"))
    return 0 if all(good) else 1


if __name__ == "__main__":
    sys.exit(main())
