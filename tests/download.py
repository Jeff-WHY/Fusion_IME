"""CI only: exercise the packaged downloader in a fresh runner, not project data/."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile

engine = sys.argv[1]
root = Path('target/測試 B2').resolve()
manifest = root / 'research/sources.tsv'
data = root / 'data'
assert not data.exists(), 'expected a clean extracted package'
rows = [line.split('\t') for line in manifest.read_text().splitlines()]
assert len(rows) == 7


def snapshot():
    assert sorted(p.name for p in data.iterdir()) == sorted(row[0] for row in rows)
    result = {}
    for name, digest, _ in rows:
        path = data / name
        assert hashlib.sha256(path.read_bytes()).hexdigest() == digest, name
        result[name] = path.stat().st_mtime_ns
    return result


with tempfile.TemporaryDirectory(prefix='B2 隔離 ') as tmp:
    home = Path(tmp)
    env = os.environ.copy()
    for key in ['HOME', 'USERPROFILE', 'XDG_CACHE_HOME', 'XDG_CONFIG_HOME', 'XDG_DATA_HOME',
                'APPDATA', 'LOCALAPPDATA', 'TMPDIR', 'TMP', 'TEMP']:
        directory = home / key
        directory.mkdir()
        env[key] = str(directory)
    args = [engine, '-NoProfile', '-NonInteractive']
    version = subprocess.check_output(args + ['-Command', '$PSVersionTable.PSVersion.ToString()'],
                                      cwd=home, env=env, text=True).strip()
    print(engine, version, root, flush=True)
    assert version.startswith('5.1.' if engine == 'powershell' else '7.')

    def run(folder, success=True):
        p = subprocess.run(args + ['-File', folder / 'Download.ps1', 'setup', '--yes'], cwd=home, env=env,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=540)
        if (p.returncode == 0) != success:
            raise AssertionError(p.stdout.decode(errors='replace'))
        assert not list((folder / 'data').glob('*.part'))
        return p.stdout

    (root / ('keyboard.exe' if os.name == 'nt' else 'keyboard')).chmod(0o755)
    run(root)
    before = snapshot()
    assert b'Downloading' not in run(root)
    assert before == snapshot(), 'a validated file was overwritten'
    print('PASS: first download, seven independent hashes and no overwrite')
