#!/usr/bin/env python3
"""The dictionaries are too big for the repository. They are kept compressed with a release of their own, and dict/lock says
which release that is and what its files have to look like.

  scripts/dict.py unpack [DIR]  write zh.bin moe.bin jp.bin en.bin ja.bin hant.bin to DIR (dict/bin); downloads what is missing
  scripts/dict.py fetch         only download, to dict/
  scripts/dict.py pack DIR      compress DIR/*.bin after rebuilding them, see data/README.md; what has not changed stays as it is
  scripts/dict.py publish       after pack: have the workflow "词库" make the release that the new dict/lock names

A dictionary is cut into pieces that a phone can unpack side by side. dict/index has a line for each: name, size, size of a
piece, and the start of its SHA-256."""
import concurrent.futures, hashlib, lzma, os, pathlib, subprocess, sys, tempfile, time, urllib.error, urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]; D = ROOT / "dict"; LOCK = D / "lock"; PIECE = 27262976
NAMES = ["zh", "moe", "jp", "en", "ja", "hant"]
HOME = os.environ.get("AYANO_DICT_URL", "https://github.com/KiriKira/ayano/releases/download")
FILTERS = [{"id": lzma.FILTER_LZMA2, "preset": 9 | lzma.PRESET_EXTREME, "dict_size": 8 << 20}]

def sha(b): return hashlib.sha256(b).hexdigest()
def lock():
    tag, *rows = LOCK.read_text().split("\n"); return tag, dict(reversed(r.split()) for r in rows if r)
def good(f, want): return f.exists() and sha(f.read_bytes()) == want
def side_by_side(f, xs):
    with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as ex: return list(ex.map(f, xs))

def fetch():
    tag, files = lock(); todo = [n for n, s in files.items() if not good(D / n, s)]
    def get(n):
        for wait in (1, 4, 15, None):
            try:
                with urllib.request.urlopen(f"{HOME}/{tag}/{n}", timeout=60) as r: b = r.read()
                break
            except (OSError, urllib.error.URLError) as e:
                if wait is None or getattr(e, "code", 0) == 404: sys.exit(f"{HOME}/{tag}/{n}: {e}")
                time.sleep(wait)
        if sha(b) != files[n]: sys.exit(f"{n} is not the file that dict/lock names")
        t = D / (n + ".part"); t.write_bytes(b); t.replace(D / n)
    if todo: print(f"{tag}: {len(todo)} files"); side_by_side(get, todo)

def index(): return [l.split() for l in (D / "index").read_text().splitlines()]
def unpack(to):
    fetch(); to.mkdir(parents=True, exist_ok=True)
    def one(row):
        n, size, piece, want = row; out = to / f"{n}.bin"
        if out.exists() and out.stat().st_size == int(size) and sha(out.read_bytes())[:12] == want: return
        b = b"".join(lzma.decompress((D / f"{n}.{i}.xz").read_bytes()) for i in range(-(-int(size) // int(piece))))
        if sha(b)[:12] != want: sys.exit(f"{n}.bin does not match dict/index")
        out.write_bytes(b)
    side_by_side(one, index())

def pack(src):
    fetch(); old = {r[0]: r for r in index()}; rows = []; jobs = []; keep = {"index", "lock"}
    for n in NAMES:
        b = (src / f"{n}.bin").read_bytes(); row = [n, str(len(b)), str(PIECE), sha(b)[:12]]; rows.append(row)
        parts = [(f"{n}.{i}.xz", b[at:at + PIECE]) for i, at in enumerate(range(0, len(b), PIECE))]; keep |= {p for p, _ in parts}
        if old.get(n) != row: jobs += parts
    if not jobs: print("nothing has changed"); return
    side_by_side(lambda j: (D / j[0]).write_bytes(lzma.compress(j[1], check=lzma.CHECK_CRC64, filters=FILTERS)), jobs)
    for f in D.glob("*.xz"):
        if f.name not in keep: f.unlink()
    (D / "index").write_text("".join(" ".join(r) + "\n" for r in rows)); tag = f"dict-{int(lock()[0].split('-')[1]) + 1}"
    LOCK.write_text(tag + "\n" + "".join(f"{sha((D / n).read_bytes())}  {n}\n" for n in sorted(keep - {"lock"})))
    print(f"{tag}: {sum((D / n).stat().st_size for n in keep) / 1e6:.1f} MB. Commit dict/lock, then scripts/dict.py publish")

def publish():
    """Files cannot be added to a release without GitHub's API. So they go to a branch, and the workflow makes a release of them and deletes it."""
    tag, files = lock(); bad = [n for n, s in files.items() if not good(D / n, s)]
    if bad: sys.exit(f"not what dict/lock says: {' '.join(bad)}")
    with tempfile.TemporaryDirectory() as t:
        git = lambda *a: subprocess.run(["git", *a], cwd=ROOT, env={**os.environ, "GIT_INDEX_FILE": f"{t}/index"}, check=True, capture_output=True, text=True).stdout.strip()
        git("read-tree", "HEAD"); git("add", "--force", "dict/lock", *(f"dict/{n}" for n in files))
        c = git("commit-tree", git("write-tree"), "-p", "HEAD", "-m", f"{tag}，发布后这条分支会自动删掉")
    subprocess.run(["git", "push", "origin", f"{c}:refs/heads/publish/{tag}"], cwd=ROOT, check=True)

a = sys.argv[1:]
match a:
    case ["fetch"]: fetch()
    case ["unpack"]: unpack(D / "bin")
    case ["unpack", to]: unpack(pathlib.Path(to))
    case ["pack", src]: pack(pathlib.Path(src))
    case ["publish"]: publish()
    case _: sys.exit(__doc__)
