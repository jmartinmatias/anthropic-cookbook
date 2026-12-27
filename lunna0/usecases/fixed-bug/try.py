"""Runs test_bug.py on the code in FOLDER and says if the result is the wanted one.
Usage: python3 -B -I try.py FOLDER fail|pass

fail: a test failed, and nothing else went wrong. A typo or a missing import is no failure.
pass: at least one test ran, and all passed."""
import shutil
import subprocess
import sys
import tempfile

# The test is loaded by its path, so nothing else of this name in FOLDER can take its place.
RUN = """
import sys, unittest
from importlib import util
sys.path.insert(0, "")
spec = util.spec_from_file_location("test_bug", "test_bug.py")
test = sys.modules["test_bug"] = util.module_from_spec(spec)
spec.loader.exec_module(test)
r = unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromModule(test))
unclear = r.errors or r.skipped or r.expectedFailures or r.unexpectedSuccesses or not r.testsRun
sys.exit(12 if unclear else 10 if r.failures else 11)
"""

folder, wanted = sys.argv[1:]
with tempfile.TemporaryDirectory() as box:
    # The copy has the same name for old and new code, so a test doesn't see which one it gets.
    code = box + "/code"
    shutil.copytree(folder, code)
    shutil.copy("test_bug.py", code)
    run = subprocess.run([sys.executable, "-B", "-I", "-c", RUN], cwd=code, timeout=60,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
print(run.stdout)
result = {10: "fail", 11: "pass"}.get(run.returncode, "an error, or no test at all")
print(f"test_bug.py has to {wanted} on {folder}/. The result: {result}")
sys.exit(result != wanted)
