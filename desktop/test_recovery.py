"""故障注入只針對隔離腳本建立的測試引擎。"""
import os
from pathlib import Path
import signal
import subprocess
import time
import gi

gi.require_version('IBus', '1.0')
from gi.repository import IBus, GLib


def check_private(pid):
    home = Path.home()
    env = os.environ
    if not (env.get('KEYBOARD_ISOLATED') == '1' and home.match('/tmp/keyboard-test.????????')
            and env['IBUS_ADDRESS'] == f'unix:path={home}/ibus.sock'
            and env['DBUS_SESSION_BUS_ADDRESS'].startswith('unix:path=/tmp/')
            and Path(f'/proc/{pid}/exe').resolve() == Path('target/release/keyboard-ibus').resolve()
            and Path(f'/proc/{pid}/environ').read_bytes().split(b'\0').count(
                f'IBUS_ADDRESS={env["IBUS_ADDRESS"]}'.encode()) == 1):
        raise SystemExit('拒絕操作非隔離引擎')


def drain():
    while GLib.MainContext.default().iteration(False):
        pass


def main():
    pid = int(os.environ['TEST_ENGINE_PID'])
    check_private(pid)
    IBus.init()
    bus = IBus.Bus.new()
    ctx = bus.create_input_context('recovery-test')
    ctx.set_capabilities(IBus.Capabilite.FOCUS | IBus.Capabilite.PREEDIT_TEXT | IBus.Capabilite.LOOKUP_TABLE)
    commits = []
    ctx.connect('commit-text', lambda _, t: commits.append(t.get_text()))
    ctx.focus_in()
    ctx.set_engine('keyboard-test')
    assert ctx.get_engine().get_name() == 'keyboard-test'
    assert ctx.process_key_event(ord('a'), 0, 0)
    started = time.monotonic()
    os.kill(pid, signal.SIGKILL)
    while (engine := ctx.get_engine()) and engine.get_name() == 'keyboard-test':
        if time.monotonic() - started > 3:
            raise TimeoutError('舊引擎未解除')
        time.sleep(.01)
    assert not ctx.process_key_event(ord('b'), 0, 0)
    print('引擎退出至按鍵放行 ms', (time.monotonic()-started)*1000)
    worker = subprocess.Popen(['target/release/keyboard-ibus'], stdout=subprocess.PIPE)
    try:
        assert worker.stdout.readline() == b'ready\n'
        assert bus.set_global_engine('keyboard-test')
        ctx.set_engine('keyboard-test')
        assert ctx.get_engine().get_name() == 'keyboard-test'
        assert not ctx.process_key_event(IBus.KEY_Return, 0, 0)
        for k in 'ab ':
            assert ctx.process_key_event(ord(k), 0, 0)
        drain()
        assert commits == ['明'], commits
        print('重啟後僅提交一次明，總耗時 s', time.monotonic()-started)
    finally:
        worker.terminate()
        worker.wait(timeout=3)


if __name__ == '__main__':
    signal.alarm(15)
    main()
