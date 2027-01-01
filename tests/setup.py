"""Offline integration: disposable extracted CLI and seven pinned public inputs."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

package, source = (Path(p).resolve() for p in sys.argv[1:])
rows = [line.split('\t') for line in (package/'research/sources.tsv').read_text().splitlines()]
assert len(rows) == 7
with tempfile.TemporaryDirectory(prefix='離線 P1 ') as temp:
    root = Path(temp)
    exe = root/('keyboard.exe' if os.name == 'nt' else 'keyboard')
    shutil.copy(package/('fusion-setup.exe' if (package/'fusion-setup.exe').is_file() else exe.name), exe)
    exe.chmod(0o755)
    (root/'research').mkdir()
    manifest = root/'research/sources.tsv'
    shutil.copy(package/'research/sources.tsv', manifest)
    env = dict(os.environ, KEYBOARD_NO_ASPELL='1', HOME=temp, USERPROFILE=temp,
               APPDATA=temp, LOCALAPPDATA=temp, XDG_CONFIG_HOME=temp, XDG_CACHE_HOME=temp)
    data = root/'data'
    requests = root/'requests'
    if os.name != 'nt':
        # Count calls, simulate the pinned upstream without sockets or a test flag in Rust.
        curl = root/'curl'
        curl.write_text('''#!/bin/sh
for url; do :; done
echo "$url" >> requests
case "$url" in
''' + ''.join(f'"{url}") cat "$FIXTURE/{name}";;\n' for name, _, url in rows) + '*) exit 1;;\nesac\n')
        curl.chmod(0o755)
        env.update(PATH=temp+':/usr/bin:/bin', FIXTURE=str(source))

    def run(*args, ok=True, text=''):
        p = subprocess.run([exe, 'dictionaries', *args], cwd=root, env=env,
                           input=text.encode(), capture_output=True, timeout=60)
        assert (p.returncode == 0) == ok, (args, p.stdout, p.stderr)
        assert not list(root.glob('.stage-*'))
        return p.stdout+p.stderr

    run('check', ok=False)
    run('setup', text='n\n', ok=False)
    original = manifest.read_bytes()
    manifest.write_bytes(original.replace(b'https://', b'http://'))
    assert b'Manifest mismatch' in run('setup', '--yes', ok=False)
    manifest.write_bytes(original)
    assert not data.exists() and not requests.exists()
    private = [root/'policy.conf', root/'recent.tsv.v2', root/'aliases']
    for path in private:
        path.write_bytes(b'test-only')
    run('import', root/'unknown', ok=False)
    run('import', source)
    run('check')
    before = {p: p.stat().st_mtime_ns for p in data.iterdir()}
    run('setup', '--yes')
    assert all(p.stat().st_mtime_ns == t for p,t in before.items()) and not requests.exists()
    bad = data/rows[0][0]
    bad.write_bytes(b'x'*bad.stat().st_size)
    run('setup', '--yes', ok=False)
    run('import', source, ok=False)
    run('repair', root/'unknown', ok=False)
    assert bad.read_bytes().startswith(b'x')
    run('repair', source)
    assert next(root.glob('dictionary-backup-*')).joinpath(bad.name).read_bytes().startswith(b'x')
    assert not requests.exists()
    if os.name != 'nt':
        import fcntl
        with (root/'.dictionary.lock').open('r+') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            assert b'busy' in run('setup', ok=False)
        bad.unlink()
        bad.symlink_to(source/bad.name)
        assert b'Unsafe' in run('repair', source, ok=False)
        bad.unlink()
        run('setup', '--yes')
        assert requests.read_text().splitlines() == [rows[0][2]]
        requests.unlink()
        data.rename(root/'first')
        run('setup', '--yes')
        assert requests.read_text().splitlines() == [r[2] for r in rows]
        requests.unlink()
        data.rename(root/'second')
        env['FIXTURE'] = str(root/'broken')
        broken = root/'broken'
        shutil.copytree(root/'second', broken)
        (broken/rows[-1][0]).write_bytes(b'bad')
        run('setup', '--yes', ok=False)
        assert not data.exists() and len(requests.read_text().splitlines()) == 9
        (root/'second').rename(data)
    for name, digest, _ in rows:
        assert hashlib.sha256((data/name).read_bytes()).hexdigest() == digest
    assert all(p.read_bytes()==b'test-only' for p in private)
    print('PASS: setup, cancel, trust, offline import, repair, preservation and transport checks')
