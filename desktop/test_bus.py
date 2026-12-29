#!/usr/bin/python3
"""D1：只用 desktop/isolated.sh /usr/bin/python3 desktop/test_bus.py。"""

import faulthandler
import math
import os
import signal
import time
import unittest
from collections import defaultdict

ENGINE = 'keyboard-test'
samples = defaultdict(list)


def drain():
    loop = GLib.MainContext.default()
    while loop.iteration(False):
        pass


def connect():
    IBus.init()
    bus = IBus.Bus.new()
    if not bus.is_connected():
        raise RuntimeError('無法連線到隔離 IBus')
    ctx = bus.create_input_context('keyboard-d1-test')
    cap = IBus.Capabilite
    ctx.set_capabilities(cap.FOCUS | cap.PREEDIT_TEXT | cap.LOOKUP_TABLE | cap.AUXILIARY_TEXT)
    ctx.focus_in()
    ctx.set_engine(ENGINE)
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        drain()
        engine = ctx.get_engine()
        if engine and engine.get_name() == ENGINE:
            return bus, ctx
        time.sleep(0.01)
    raise RuntimeError(f'{ENGINE} 未就緒，不送鍵')


@unittest.skipUnless(__name__ == "__main__", "只可由隔離腳本直接執行")
class BusCases(unittest.TestCase):
    def setUp(self):
        self.cursor = 0
        self.preedit = ''
        self.page = []
        self.commits = []
        for name, callback in [
            ('commit-text', lambda _, t: self.commits.append(t.get_text())),
            ('update-preedit-text', lambda _, t, pos, show:
                (setattr(self, 'cursor', pos), setattr(self, 'preedit', t.get_text() if show else ''))),
            ('hide-preedit-text', lambda _: setattr(self, 'preedit', '')),
            ('update-lookup-table', self.lookup),
            ('hide-lookup-table', lambda _: self.page.clear()),
        ]:
            self.addCleanup(ctx.disconnect, ctx.connect(name, callback))
        ctx.reset()
        self.assertEqual(ctx.get_engine().get_name(), ENGINE)
        drain()
        self.cleared()

    def lookup(self, _, table, visible):
        self.orientation = table.get_orientation()
        size = table.get_page_size() or 5
        start = table.get_cursor_pos() // size * size
        end = min(start + size, table.get_number_of_candidates())
        self.page = [table.get_candidate(i).get_text() for i in range(start, end)] if visible else []

    def key(self, name, handled=True, state=0, group='一般'):
        step = f'{self.id()} {group} {name} state={int(state)}'
        value = IBus.unicode_to_keyval(name) if len(name) == 1 else getattr(IBus, 'KEY_' + name)
        signal.alarm(5)
        start = time.perf_counter_ns()
        result = ctx.process_key_event(value, 0, state)
        drain()
        ms = (time.perf_counter_ns() - start) / 1e6
        signal.alarm(15)
        samples[group].append(ms)
        self.assertEqual(result, handled, step)
        self.assertLess(ms, 5000, step)

    def type_text(self, text, group='一般'):
        for c in text:
            self.key(c, group=group)
        self.assertEqual(self.preedit, text)
        self.assertEqual(self.commits, [])

    def cleared(self, *expected):
        self.assertEqual(self.commits, list(expected))
        self.assertEqual(self.preedit, '')
        self.assertEqual(self.page, [])

    @unittest.skipUnless(os.getenv('KEYBOARD_ISOLATED')=='1' and os.path.isfile(os.path.join(os.environ.get('HOME',''),'.local/share/keyboard-test/enable-recent')),'只測記憶模式')
    def test_recent(self):
        from pathlib import Path
        path = Path.home()/'.local/share/keyboard-test/recent.tsv.v2'
        self.assertFalse(path.exists())
        self.type_text('hello')
        self.key('space')
        self.assertEqual(self.page[0], 'world')
        self.key('Tab')
        self.assertEqual(self.commits, ['hello ', 'world '])
        self.key('F13')
        self.assertEqual(self.page[:2], ['world','hello'])
        self.key('Down')
        self.key('Return')
        self.assertEqual(self.commits[-1], 'hello ')
        self.assertEqual(path.stat().st_mode & 0o777,0o600)
        saved = path.read_bytes()
        self.assertIn(b'hello\tworld',saved)
        ctx.set_content_type(IBus.InputPurpose.PASSWORD,0)
        self.key('F13',False)
        self.key('a',False)
        self.assertEqual(self.page,[])
        self.assertEqual(path.read_bytes(), saved)
        ctx.set_content_type(IBus.InputPurpose.FREE_FORM,0)

    def test_mouse(self):
        panel = IBus.PanelService.new(bus.get_connection())
        self.assertEqual(bus.request_name(IBus.SERVICE_PANEL,0),1)
        self.addCleanup(bus.release_name,IBus.SERVICE_PANEL)
        self.addCleanup(panel.destroy)
        cap=IBus.Capabilite
        self.addCleanup(ctx.set_capabilities,cap.FOCUS|cap.PREEDIT_TEXT|cap.LOOKUP_TABLE|cap.AUXILIARY_TEXT)
        ctx.set_capabilities(cap.FOCUS|cap.PREEDIT_TEXT)
        panel.connect("update-lookup-table",self.lookup)
        ctx.focus_out();ctx.focus_in();ctx.get_engine();drain()
        def click(index):
            panel.candidate_clicked(index,1,0)
            deadline=time.monotonic()+1
            while not self.commits and time.monotonic()<deadline:
                drain(); time.sleep(.002)
            drain()
        self.type_text('zb')
        for _ in range(5): self.key('Down')
        time.sleep(.04);drain()
        expected=self.page[1].split()[1]
        click(1)
        self.assertEqual(self.commits,[expected])
        if os.path.isfile(os.path.join(os.environ['HOME'],'.local/share/keyboard-test/enable-recent')):
            self.commits.clear(); self.type_text('wirm'); self.key('Tab')
            time.sleep(.04); drain()
            self.assertGreaterEqual(len(self.page),2)
            second=self.page[1];self.commits.clear();click(1);self.assertEqual(self.commits,[second])
            self.commits.clear();self.key('F13');time.sleep(.04);drain()
            self.assertGreaterEqual(len(self.page),2)
            recent=self.page[1]; click(1); self.assertEqual(self.commits,[recent])

    def test_priority(self):
        m=IBus.ModifierType
        self.type_text('my'); self.assertEqual(self.page[:2],['下','my'])
        self.key('Shift_L',False); self.key('Shift_L',False,m.RELEASE_MASK)
        self.assertEqual(self.page[:2],['my','下'])
        self.key('Escape'); self.type_text('thsi');self.assertEqual(self.page[0],'this')
        self.key('Shift_L',False);self.key('Shift_L',False,m.RELEASE_MASK)
        self.assertEqual(self.page[0],'𦳰');self.key('Escape')
        for _ in range(3): self.key('Shift_L',False)
        self.key('Shift_L',False,m.RELEASE_MASK)
        self.type_text('my');self.assertEqual(self.page[0],'下');self.key('Escape')
        self.type_text('my');self.key('Down')
        for _ in range(2):
            self.key('Shift_L',False);self.key('Shift_L',False,m.RELEASE_MASK)
        self.key('space');self.cleared('my ');self.commits.clear()
        self.type_text('H');self.assertEqual(self.page,[])
        self.key('e');self.assertTrue(self.page);self.key('BackSpace');self.assertEqual(self.page,[])
        self.key('Escape');self.type_text('USB');self.assertEqual(self.page,[]);self.key('space',False);self.cleared('USB')

    def test_deferred(self):
        if not os.getenv('DEFER_TEST'): self.skipTest('只測延遲模式')
        for key in ['Tab','space','1']:
            self.type_text('hello');self.key(key);self.assertEqual((self.preedit,self.cursor),(' ',1));self.key(',');self.key('w')
            self.assertEqual(self.commits,['hello',',',' ']); self.assertEqual(self.preedit,'w');self.key('Escape');self.commits.clear()
        self.type_text('Really');self.key('Tab');self.key('?');self.key('!');self.key('BackSpace');self.cleared('Really','?','!')

    def test_revision(self):
        self.type_text('cangjie')
        self.key('Tab'); self.assertEqual(self.preedit,'金門gjie');self.assertEqual(self.cursor,6)
        self.key('BackSpace'); self.assertEqual(self.preedit,'cangjie');self.assertEqual(self.cursor,7)
        self.key('BackSpace'); self.assertEqual(self.preedit,'cangji')
        self.key('Escape'); self.cleared()
        self.type_text('Zb'); self.assertFalse(any('明' in x for x in self.page))
        self.key('Escape')
        self.type_text('Q'*128,'uppercase')
        for _ in range(128): self.key('BackSpace',group='upper-backspace')
        self.cleared()
        self.type_text('phqm'); self.assertEqual(self.page[0],'性')
        self.key('Escape');self.cleared()

    def test_punctuation(self):
        cap=IBus.Capabilite
        base=cap.FOCUS|cap.PREEDIT_TEXT|cap.LOOKUP_TABLE|cap.AUXILIARY_TEXT
        self.addCleanup(ctx.set_capabilities,base)
        ctx.set_capabilities(base|cap.SURROUNDING_TEXT)
        deleted=[]
        self.addCleanup(ctx.disconnect,ctx.connect('delete-surrounding-text',lambda _,offset,n:deleted.append((offset,n))))
        def context(text):
            ctx.set_surrounding_text(IBus.Text.new_from_string(text),len(text),len(text))
        context('甲')
        self.type_text('firmware'); self.key('Tab')
        context('甲firmware '); self.key('，')
        self.assertEqual(deleted,[(-1,1)])
        self.assertEqual(self.commits,['firmware ','，'])
        context('甲firmware，');self.commits.clear()
        self.type_text('llhedm');self.key('Tab');self.assertEqual(self.commits,['版本'])
        self.key('Escape',bool(self.page))
        ctx.set_capabilities(base);self.commits.clear();self.type_text('hello');self.key('Tab');self.key(',',False)
        self.assertEqual(deleted,[(-1,1)])

    def test_chinese(self):
        self.type_text('wirm')
        self.assertEqual(self.orientation, IBus.Orientation.HORIZONTAL)
        self.assertTrue(any('國' in s for s in self.page), self.page)
        self.assertTrue(any('国' in s for s in self.page), self.page)
        self.key('space')
        self.cleared('國')

    def test_english(self):
        self.type_text('functoin')
        self.assertTrue(any('function' in s for s in self.page), self.page)
        self.key('Tab')
        self.cleared('function ')

    def test_raw(self):
        self.type_text('functoin')
        self.key('Return')
        self.cleared('functoin')

    def test_wildcard(self):
        self.type_text('zb')
        matches = [i for i, s in enumerate(self.page, 1) if '明' in s and 'ab' in s.lower()]
        self.assertTrue(matches, self.page)
        self.key(str(matches[0]))
        self.cleared('明')

    def test_pages(self):
        self.type_text('zb')
        first = self.page
        self.assertEqual(len(first), 5)
        for _ in range(5):
            self.key('Down')
        self.assertEqual(len(self.page), 5)
        self.assertNotEqual(first, self.page)
        self.key('Up')
        self.assertEqual(first, self.page)
        self.key('Escape')
        self.cleared()

    def test_cancel_and_resume(self):
        self.type_text('ab')
        self.key('Escape')
        self.cleared()
        for key in ('Escape', 'BackSpace', 'Tab', 'space', 'Return'):
            self.key(key, False)
        self.cleared()
        self.type_text('ab')
        self.key('space')
        self.cleared('明')

    def test_focus(self):
        self.type_text('ab')
        ctx.focus_out()
        ctx.focus_in()
        self.assertEqual(ctx.get_engine().get_name(), ENGINE)
        drain()
        self.key('Return', False)
        self.cleared()

    def test_modifiers(self):
        m = IBus.ModifierType
        self.type_text('ab')
        for mask in (m.CONTROL_MASK, m.MOD1_MASK, m.SUPER_MASK, m.RELEASE_MASK):
            self.key('c', False, mask)
            self.assertEqual(self.preedit, 'ab')
        self.key('Return')
        self.cleared('ab')

    def test_private_and_unbound(self):
        for n in range(13, 21):
            self.key(f'F{n}', False)
        self.key('2', False, IBus.ModifierType.MOD1_MASK)
        self.type_text('ab')
        for purpose, hints in [(IBus.InputPurpose.PASSWORD, 0), (IBus.InputPurpose.PIN, 0),
                               (IBus.InputPurpose.FREE_FORM, IBus.InputHints.PRIVATE)]:
            ctx.set_content_type(purpose, hints)
            self.key('a', False)
            self.cleared()
        ctx.set_content_type(IBus.InputPurpose.FREE_FORM, 0)
        self.type_text('ab')
        self.key('space')
        self.cleared('明')

    def test_corrections(self):
        for raw, expected in [('neccessay', 'necessary '), ('funciotnal', 'functional '),
                              ('anmk', '𨳨'), ('sgjwpa', '聽日'), ('bkzzf', '鷄')]:
            self.type_text(raw)
            self.key('Tab')
            self.cleared(expected)
            self.commits.clear()

    def test_no_match(self):
        raw = 'zxqvxqvxqvxqvxqvxqvxqvxq'
        for key in ('Tab', 'space'):
            self.type_text(raw, '無候選')
            self.assertEqual(self.page, [])
            self.key(key, False)
            self.cleared(raw)
            self.commits.clear()

    def test_five_z(self):
        for _ in range(100):
            for n in range(1, 6):
                self.key('z', group='z' * n)
                self.assertEqual(self.preedit, 'z' * n)
                self.assertTrue(self.page)
            self.key('Escape', group='五碼 Z 後取消')
            self.cleared()

    def test_long_and_backspace(self):
        text = 'qvxk' * 32
        self.type_text(text, '長串')
        for n in reversed(range(len(text))):
            self.key('BackSpace', group='快速退格')
            self.assertEqual(self.preedit, text[:n])
        self.cleared()
        self.key('BackSpace', False)
        self.type_text('ab')
        self.key('space')
        self.cleared('明')


def report():
    print('process_key_event + 待處理訊號（ms）')
    for name, times in samples.items():
        ordered = sorted(times)
        n = len(times)
        p50, p95, p99 = (ordered[math.ceil(n * p) - 1] for p in (.50, .95, .99))
        print(f'{name}: n={n} p50={p50:.3f} p95={p95:.3f} p99={p99:.3f} max={ordered[-1]:.3f}')


if __name__ == '__main__':
    session = os.getenv('DBUS_SESSION_BUS_ADDRESS', '')
    home = os.getenv('HOME', '')
    if (os.getenv('KEYBOARD_ISOLATED') != '1' or not session.startswith('unix:')
            or f'/run/user/{os.getuid()}/bus' in session
            or not home.startswith('/tmp/keyboard-test.')
            or os.getenv('XDG_RUNTIME_DIR') != home
            or os.getenv('IBUS_ADDRESS') != f'unix:path={home}/ibus.sock'):
        raise SystemExit('拒絕連線：請使用 desktop/isolated.sh 並指定私有 IBus 位址')

    import gi
    gi.require_version('IBus', '1.0')
    from gi.repository import GLib, IBus

    faulthandler.register(signal.SIGALRM, chain=True)
    # 即使 GI 同步呼叫阻塞，亦由作業系統終止測試進程。
    signal.alarm(15)
    bus, ctx = connect()
    try:
        result = unittest.main(verbosity=2, exit=False).result
    finally:
        report()
        ctx.focus_out()
        ctx.destroy()
        signal.alarm(0)
    raise SystemExit(not result.wasSuccessful())
