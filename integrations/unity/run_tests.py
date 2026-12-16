"""Builds the native library, puts it into the Unity package and runs the package's tests in the
Unity editor without a window (docs/phases/phase-05/PLAN.md section 9).

    python integrations/unity/run_tests.py
    python integrations/unity/run_tests.py --platform EditMode
    python integrations/unity/run_tests.py --unity "C:/path/to/Unity.exe"

The editor version is the one the test project names (TestProject/ProjectSettings/ProjectVersion.txt).
Nothing is installed. The project must not be open in an editor at the same time.

Exit code 0 only if every test of the package ran and passed. Unity's own exit code is not
enough: it is 0 also when no test was run at all. So the tests in the results file are counted
and compared with the tests in the source files.

Files it writes, all ignored by git: target/unity/ (results and logs), the library under the
package's Plugins folder, and what Unity makes in the test project.
"""

import argparse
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
TIME_LIMIT_SECONDS = 1800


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


def tests_in_source(folder):
    """The test methods: the method after each [Test] or [UnityTest]."""
    found = []
    for file in sorted(folder.glob("*.cs")):
        text = file.read_text(encoding="utf-8")
        found += re.findall(r"^\s*\[(?:Unity)?Test\]\s+public \w+ (\w+)\(", text, re.MULTILINE)
    return sorted(found)


def run(unity, platform):
    OUT.mkdir(parents=True, exist_ok=True)
    results, log = OUT / f"{platform}.xml", OUT / f"{platform}.log"
    results.unlink(missing_ok=True)
    # No -quit: with it the test framework does not run (its own message says so).
    command = [str(unity), "-batchmode", "-nographics", "-projectPath", str(PROJECT), "-runTests",
               "-testPlatform", platform, "-testResults", str(results), "-logFile", str(log)]
    print("$", " ".join(command), flush=True)
    code = subprocess.run(command, timeout=TIME_LIMIT_SECONDS).returncode
    print(f"{platform}: Unity's exit code is {code}; the log is {log}")
    if not results.exists():
        print(f"{platform}: FAILED: there is no results file. The editor ended early, or the code "
              "does not compile. The log says which.")
        return False
    cases = list(ElementTree.parse(results).getroot().iter("test-case"))
    for case in cases:
        print(f"  {case.get('result'):8} {case.get('name')}")
        message = case.find("./failure/message")
        if message is not None and message.text:
            print("           " + message.text.strip().splitlines()[0])
    wanted, ran = tests_in_source(TESTS[platform]), sorted(case.get("methodname") for case in cases)
    passed = sum(case.get("result") == "Passed" for case in cases)
    print(f"{platform}: {passed} of {len(wanted)} tests passed")
    if wanted != ran:
        print(f"{platform}: FAILED: the source has {wanted}, the run had {ran}")
        return False
    return bool(wanted) and passed == len(wanted) and code == 0


def main():
    parser = argparse.ArgumentParser(description="Runs the Unity tests of the package.")
    parser.add_argument("--unity", type=pathlib.Path, help="the editor's Unity.exe")
    parser.add_argument("--platform", choices=sorted(TESTS), help="one of the two; both without it")
    options = parser.parse_args()
    unity = options.unity or find_unity()
    if not unity.exists():
        print(f"FAILED: there is no editor at {unity}")
        return 1
    print(f"editor: {unity}")
    build_library()
    platforms = [options.platform] if options.platform else sorted(TESTS)
    good = [run(unity, platform) for platform in platforms]
    print("UNITY TESTS: " + ("PASSED" if all(good) else "FAILED"))
    return 0 if all(good) else 1


if __name__ == "__main__":
    sys.exit(main())
