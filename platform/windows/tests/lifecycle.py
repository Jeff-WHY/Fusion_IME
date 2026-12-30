"""File-only tests in an empty CI sandbox. Never register an IME."""
import shutil, subprocess, tempfile
from pathlib import Path

with tempfile.TemporaryDirectory() as tmp:
    base = Path(tmp)/'alpha-test-only'
    base.mkdir()
    source = base/'source'
    source.mkdir()
    rescue = base/'standalone.exe'
    shutil.copy('target/fixture.exe',rescue)
    for file in ('target/fixture.exe','target/engineering/engine.exe','target/engineering/service.dll'):
        shutil.copy(file,source)
    root = base/'FusionIME-Alpha'
    sentinel = base/'Stable'
    sentinel.write_bytes(b'unrelated')
    def run(op, expected=0):
        exe = source/'fixture.exe' if op in ('stage','repair') else rescue
        flag = '--confirm-clean-alpha1' if op=='clean' else '--apply'
        rc = subprocess.run([exe,op,flag],cwd=base,timeout=10).returncode
        assert rc==expected,(op,rc)
        assert sentinel.read_bytes()==b'unrelated'
    run('stage');run('stage')
    journal=root/'ownership-v1'
    marker=journal.read_bytes()
    folder=next(root.glob('Alpha1-*'))
    journal.write_bytes(b'foreign');run('remove',6);journal.write_bytes(marker)
    (folder/'engine.exe').unlink();run('repair')
    with (folder/'service.dll').open('rb'):
        run('remove',8)
    run('remove');run('remove');assert not root.exists()
    run('stage');shutil.rmtree(source);shutil.rmtree(folder)
    run('clean');assert not root.exists()
    print('PASS: staging, duplicate, broken journal, repair, locked retry, missing binaries, standalone cleanup')
