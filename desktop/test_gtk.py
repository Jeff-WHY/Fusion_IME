"""由 gtk-test.sh 啟動；不向現有桌面送鍵，不直接呼叫引擎處理按鍵。"""
import faulthandler
import os
from pathlib import Path
import sys
import time


def isolated_display(probe):
    display = Path(os.environ.get('WAYLAND_DISPLAY', ''))
    home = Path.home()
    session = os.getenv('DBUS_SESSION_BUS_ADDRESS', '')
    if not (display.match('/tmp/kbd-gtk.????????/kbd') and display.is_socket()
            and display.resolve() == display and str(display) == sys.argv[1]
            and home == Path(os.getenv('XDG_RUNTIME_DIR', ''))
            and session.startswith('unix:path=/tmp/')):
        raise SystemExit('請使用 desktop/gtk-test.sh 啟動隔離環境')
    if probe:
        if home != display.parent or session.split(',')[0] != f'unix:path={home}/bus':
            raise SystemExit('未偵測到私有顯示匯流排')
    elif not (os.getenv('KEYBOARD_ISOLATED') == '1' and home.match('/tmp/keyboard-test.*')
              and os.getenv('IBUS_ADDRESS') == f'unix:path={home}/ibus.sock'):
        raise SystemExit('未偵測到隔離 IBus')
    return display


# Linux evdev 鍵碼，使用預設美式配置。
CODES = {ch: start + i for start, row in [(16, 'qwertyuiop'), (30, 'asdfghjkl'),
                                         (44, 'zxcvbnm')] for i, ch in enumerate(row)}
CODES.update(F13=183, F14=184, Escape=1, Tab=15, Return=28, space=57, BackSpace=14, Shift=42)
CODES.update({'1': 2, '6': 7, '3':4,'2':3,'-':12, '.': 52, 'Left': 105, 'Ctrl': 29, ',':51, '/':53, '9':10, '0':11, 'quote':40, 'comma':51})


def run(display, probe):
    import gi
    gi.require_version('Gtk', '3.0')
    from gi.repository import Gio, GLib, Gtk

    # 永遠明確連線到測試合成器的私有 socket，絕不使用預設桌面匯流排。
    flags = Gio.DBusConnectionFlags
    conn = Gio.DBusConnection.new_for_address_sync(
        f'unix:path={display.parent}/bus',
        flags.AUTHENTICATION_CLIENT | flags.MESSAGE_BUS_CONNECTION, None, None)

    def remote(method, args=None):
        create = method == 'CreateSession'
        return conn.call_sync(
            'org.gnome.Mutter.RemoteDesktop',
            '/org/gnome/Mutter/RemoteDesktop' if create else session,
            'org.gnome.Mutter.RemoteDesktop' + ('' if create else '.Session'),
            method, args, None, Gio.DBusCallFlags.NO_AUTO_START, 2000, None).unpack()

    def send(name, down):
        remote('NotifyKeyboardKeycode', GLib.Variant('(ub)', (CODES[name], down)))

    def key(name):
        shifted = len(name) == 1 and name.isupper()
        if shifted:
            send('Shift', True)
            name = name.lower()
        send(name, True)
        send(name, False)
        if shifted:
            send('Shift', False)

    session, = remote('CreateSession')
    remote('Start')
    key('Escape')  # 先讓無頭 Wayland seat 具備鍵盤，再建立視窗。
    window = Gtk.Window()
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
    window.add(box)
    a, b = Gtk.Entry(), Gtk.Entry()
    preedit = {a: '', b: ''}
    for entry in preedit:
        entry.set_property('im-module', 'gtk-im-context-simple' if probe else 'ibus')
        entry.connect('preedit-changed', lambda widget, text: preedit.update({widget: text}))
        box.add(entry)
    window.show_all()
    window.present()

    def wait_for(label, condition, timeout=4):
        end = time.monotonic() + timeout
        while not condition():
            if time.monotonic() >= end:
                state = [(e.has_focus(), e.get_text(), p) for e, p in preedit.items()]
                raise TimeoutError(f'{label} 逾時；A/B (焦點, 文字, 組字) = {state}')
            if not GLib.MainContext.default().iteration(False):
                time.sleep(.001)

    def focus(entry):
        entry.grab_focus()
        entry.set_position(-1)
        wait_for('焦點', lambda: window.get_mapped() and entry.has_focus())

    def check(entry, text, composing, label):
        wait_for(label, lambda: entry.has_focus() and entry.get_text() == text
                 and preedit[entry] == composing)

    def compose(entry, raw):
        before = entry.get_text()
        for i, ch in enumerate(raw, 1):
            key(ch)
            check(entry, before, raw[:i], raw[:i])

    def commit(entry, raw, action, expected):
        before = entry.get_text()
        compose(entry, raw)
        key(action)
        check(entry, before + expected, '', f'{raw} {action}')
        print(f'{raw} {action} → {expected!r}', flush=True)

    def recent_hardware(entry):
        # 送 evdev 鍵碼，經 Mutter/XKB 轉成 keysym，不直接呼叫 IBus。
        entry.set_text(''); entry.set_position(-1)
        commit(entry,'ab','space','明')
        key('F13'); key('Return')
        check(entry,'明明','','F13 recent via Wayland')
        print('Wayland F13 → recent → Enter OK',flush=True)

    def editing_cases():
        # 每案從第二欄開始，Shift+Tab 應由 GTK 將焦點移回第一欄。
        original = '原有文字'
        first = a.get_text()
        copies = []
        b.connect('copy-clipboard', lambda entry: copies.append(entry.get_text()))
        failures = []
        for action in ('.', '6', 'Shift+Tab', 'Ctrl+C', 'BackSpace'):
            focus(a)
            wait_for('重置第二欄', lambda: not preedit[b])
            b.set_text(original)
            focus(b)
            compose(b, 'ab')
            expected = original
            pending = ''
            target = b
            if action in ('.', '6'):
                key(action)
                expected += 'ab' + action
            elif action == 'BackSpace':
                # 應用程式插入點在文字末端；只將組字游標移至首位。
                for name in ('Left', 'Left', 'BackSpace', 'x'):
                    key(name)
                pending = 'xab'  # 後續鍵亦確認退格已處理，且游標確在首位。
            else:
                modifier, name = action.split('+')
                send(modifier, True)
                key(name.lower() if len(name) == 1 else name)
                send(modifier, False)
                if modifier == 'Shift':
                    target = a
                else:
                    pending = 'ab'
            try:
                wait_for(action, lambda: target.has_focus() and a.get_text() == first
                         and b.get_text() == expected and preedit[b] == pending
                         and (action != 'Ctrl+C' or copies == [original]), timeout=2)
                print(f'{action} 通過', flush=True)
            except TimeoutError as exc:
                failures.append(action)
                print(f'{exc}；預期 B = {(expected, pending)}，複製訊號 = {copies}', flush=True)
        return failures

    focus(a)
    focus(b)
    focus(a)
    print('GTK 3 Wayland: 焦點 A → B → A 通過', flush=True)
    failures = []
    if probe:
        key('1')
        check(a, '1', '', '虛擬鍵盤')
        print('Wayland 按鍵通過（未測試引擎）')
    else:
        gi.require_version('IBus', '1.0')
        from gi.repository import IBus
        IBus.init()
        bus = IBus.Bus.new()
        wait_for('keyboard-test', lambda: (engine := bus.get_global_engine())
                 and engine.get_name() == 'keyboard-test' and bus.current_input_context())
        # 只用合成欄位；先等待 GTK 傳送新游標位置及周邊文字。
        deferred=bool(os.getenv('DEFER_TEST'))
        def seed(text,at):
            focus(b);a.set_text(text);focus(a);a.set_position(at)
            end=time.monotonic()+.025
            while time.monotonic()<end:
                if not GLib.MainContext.default().iteration(False): time.sleep(.001)
        def rollover_cases():
            # English first: in Chinese-first mode the legitimate first hit for am is 旦.
            key('Shift')
            count = 0
            for letter in ('i','a'):
                for confirm in ('space','Tab'):
                    for order in ('normal','late','held','space-first'):
                        for rapid in (False,True):
                            label = (letter,confirm,order,rapid)
                            seed('',0)
                            for ch in 'think': key(ch)
                            key(confirm)
                            if not rapid:
                                check(a,'think' if deferred else 'think ', ' ' if deferred else '',label)
                            send('Shift',True);send(letter,True)
                            if not rapid:
                                check(a,'think ',letter.upper(),label)
                                assert a.get_position()==6
                            if order in ('normal','late'): send(letter,False)
                            if order=='normal': send('Shift',False)
                            send('space',True)
                            if order=='space-first': send('space',False)
                            if order!='normal': send('Shift',False)
                            if order in ('held','space-first'): send(letter,False)
                            if order!='space-first': send('space',False)
                            prefix='think '+letter.upper()+' '
                            if not rapid:
                                check(a,prefix,'',label)
                                # Some hosts reset the input context after inserting a space.
                                a.reset_im_context()
                            key('a');key('m');key('space')
                            text=prefix+'am'+('' if deferred else ' ')
                            check(a,text,' ' if deferred else '',label)
                            assert a.get_position()==len(text),label
                            count+=1
            for letter in ('I','A'):
                seed('',0);compose(a,letter);key('BackSpace');check(a,'','','editable')
                commit(a,letter,'space',letter+' ')
                key('space');check(a,letter+'  ','','manual')
                seed('',0);compose(a,'think');key('Tab')
                check(a,'think' if deferred else 'think ', ' ' if deferred else '', 'think')
                key('space'); manual='think ' if deferred else 'think  '
                check(a,manual,'','explicit separator')
                compose(a,letter);key('space');check(a,manual+letter+' ','','preserve manual')
                seed('  next',1);compose(a,letter);key('space')
                check(a,' '+letter+'  next','','preserve right space')
                assert a.get_position()==3
            # 大寫 I 留在組字，長停頓後才按 Space，仍須只提交一次。
            seed('',0);compose(a,'think');key('space')
            check(a,'think' if deferred else 'think ', ' ' if deferred else '', 'before pause')
            send('Shift',True);key('i');check(a,'think ','I','before pause')
            time.sleep(.6);key('space');send('Shift',False)
            check(a,'think I ','','after pause');commit(a,'am','Return','am')
            for word in ('IME','API','Internet'):

                seed('',0);commit(a,word,'Return',word)
            seed('',0);compose(a,'I');key('2');check(a,'I2','','I2')
            commit(a,'C','space','C ')
            seed('',0);compose(a,'I');key('quote');key('m');key('space');check(a,"I'm ",'','apostrophe')
            key('Shift');seed('',0)
            commit(a,'i','space','戈');commit(a,'a','space','日')
            seed('',0)
            print(f'Capital rollover: {count} sequences and editing controls OK',flush=True)
        rollover_cases()
        for row in Path('research/r7.tsv').read_text().splitlines():
            case,left,part,word=row.split('\t')
            for action in ('Tab','space'):
                seed(left,len(left))
                for i,ch in enumerate(part,1):
                    key('quote' if ch=="'" else ch)
                    check(a,left,part[:i],row)
                key(action)
                expected=(left+'尸' if case=='R7m' else word)
                english=case!='R7m'
                expected+=' ' if english and not deferred else ''
                check(a,expected,' ' if english and deferred else '',row+' '+action)
                assert a.get_position()==len(expected),row
        for action in ('Tab','space'):
            seed('works',4);compose(a,'er');key(action);check(a,'workers','','R7p')
            assert a.get_position()==6
            seed('update next',6);compose(a,'d');key(action);check(a,'updated next','','right space')
            assert a.get_position()==7
        seed('',0)
        print('GTK R7 a-m, n, p: 96 operations including missing-word controls')
        if os.getenv('DEFER_TEST'):
            compose(a,'method'); key('space')
            check(a,'method',' ','method preview')
            key('B');check(a,'method ','B','single B')
            key('space');check(a,'method B ','','single B commit')
            print('method B: one letter')
            for action,delay in [('Tab',0),('Tab',2),('space',0),('1',0)]:
                a.set_text('');a.set_position(-1)
                compose(a,'hello');key(action);check(a,'hello',' ','preview')
                time.sleep(delay);key(',');check(a,'hello,',' ','comma')
                key('w');check(a,'hello, ','w','pending')
                key('Escape');check(a,'hello, ','','cancel')
            compose(a,'world');key('space');check(a,'hello, world',' ','preview');key('BackSpace');check(a,'hello, world','','no delete')
            compose(a,'method');key('space');check(a,'hello, worldmethod',' ','pending')
            key('space');check(a,'hello, worldmethod ','','single space')
            key('B');check(a,'hello, worldmethod ','B','manual B');key('space');check(a,'hello, worldmethod B ','','manual B commit')
            a.set_text('a keyboard');a.set_position(1)
            compose(a,'new');key('Tab');check(a,'anew keyboard','','existing space')
            if (Path.home()/'.local/share/keyboard-test/enable-recent').is_file():
                a.set_text('');a.set_position(-1)
                commit(a,'ab','space','明')
                send('Shift',True);key('1');send('Shift',False)
                check(a,'明天','','deferred prediction')
                compose(a,'hello');key('space');check(a,'明天hello',' ','preview')
                send('Shift',True);key('1');send('Shift',False)
                check(a,'明天hello!',' ','deferred punctuation')
                print('Deferred Shift prediction and ! OK')
                recent_hardware(a)
            window.destroy();remote('Stop');return
        commit(a, 'WiRm', 'Return', 'WiRm')
        commit(a, 'functoin', 'Return', 'functoin')
        commit(a, 'wirm', 'space', '國')
        commit(a, 'ab', '1', '明')
        commit(a, 'functoin', 'Tab', 'function ')
        commit(a, 'ab', 'Escape', '')
        saved = a.get_text()
        compose(a, 'ab')
        focus(b)
        check(b, '', '', '切換焦點')
        wait_for('失焦清除', lambda: not preedit[a] and a.get_text() == saved)
        commit(b, 'wirm', 'space', '國')
        focus(a)
        check(a, saved, '', '返回焦點')
        # 不逐鍵等待 GTK，驗證快速連打後無殘留、漏鍵或重複提交。
        for i in range(1, 6):
            for name in [*'zzzzz', 'BackSpace', 'Escape', 'a', 'b', 'space']:
                key(name)
            check(a, saved + '明' * i, '', f'連打第 {i} 輪')
        key('1')
        check(a, saved + '明' * 5 + '1', '', '無組字數字放行')
        if b.get_text() != '國' or preedit[b]:
            raise AssertionError('按鍵洩漏到失焦欄位')
        print('失焦清除、快速連打 5 輪及恢復輸入通過')
        failures = editing_cases()
        focus(a)
        before=a.get_text()
        compose(a,'cangjie')
        key('Tab'); check(a,before,'金門gjie','partial')
        key('BackSpace'); check(a,before,'cangjie','undo')
        key('BackSpace'); check(a,before,'cangji','backspace')
        key('Escape'); check(a,before,'','cancel')
        commit(a,'phqm','space','性')
        commit(a,'Zb','Return','Zb')
        commit(a,'hello','Tab','hello ')
        key(',');check(a,before+'性Zbhello, ','','R5 comma')
        assert a.get_position()==len(a.get_text())
        def punct(ch, expected):
            shifted={'?':'/', '!':'1', '"':'quote', '(':'9', ')':'0'}
            if ch in shifted: send('Shift',True)
            key(shifted.get(ch,ch))
            if ch in shifted: send('Shift',False)
            check(a,expected,'',ch)
            assert a.get_position()==len(expected)
        prefix=a.get_text()
        commit(a,'Really','space','Really ')
        punct('?',prefix+'Really? ')
        punct('!',prefix+'Really?! ')
        prefix=a.get_text()
        punct('"',prefix+'"')
        commit(a,'hello','1','hello ')
        punct('"',prefix+'"hello" ')
        prefix=a.get_text()
        punct('(',prefix+'(')
        commit(a,'world','Tab','world ')
        punct(')',prefix+'(world) ')
        prefix=a.get_text()
        commit(a,'hello','Tab','hello ')
        key('space');check(a,prefix+'hello  ','','manual')
        punct(',',prefix+'hello  ,')
        for stem,tail in [('don','t'),('Jeff','s')]:
            prefix=a.get_text()
            compose(a,stem); key('quote'); key(tail); key('space')
            check(a,prefix+stem+"'"+tail+' ','','apostrophe')
        prefix=a.get_text()
        for word in ('He','said'):
            commit(a,word,'Tab',word+' ')
        punct('"',prefix+'He said "')
        commit(a,'hello','space','hello ')
        punct('"',prefix+'He said "hello" ')
        commit(a,'yesterday','Tab','yesterday ')
        punct('.',prefix+'He said "hello" yesterday. ')
        prefix=a.get_text()
        commit(a,'Hello','Tab','Hello ')
        punct('(',prefix+'Hello (')
        commit(a,'world','Tab','world ')
        punct(')',prefix+'Hello (world) ')
        commit(a,'again','Tab','again ')
        punct('.',prefix+'Hello (world) again. ')
        prefix=a.get_text()
        commit(a,'mlwkydhml','Tab','更新')
        commit(a,'firmware','Tab','firmware ')
        commit(a,'llhedm','Tab','版本')
        check(a,prefix+'更新firmware 版本','','mixed')
        commit(a,'USB','space','USB ')
        commit(a,'STM','3','STM3'); previous=a.get_text();key('2');check(a,previous+'2','','digit')
        commit(a,'FPGA',',','FPGA,')
        prefix=a.get_text()
        compose(a,'GPIO');send('Shift',True);key('-');send('Shift',False)
        check(a,prefix+'GPIO_','','underscore');commit(a,'PIN','space','PIN ')
        commit(a,'my','space','下')
        key('Shift');commit(a,'my','space','my ')
        key('Shift');commit(a,'my','space','下')
        if (Path.home()/'.local/share/keyboard-test/enable-recent').is_file():
            def chord(name):
                send('Shift',True);key(name);send('Shift',False)
            prefix=a.get_text()
            commit(a,'ab','space','明');chord('1');check(a,prefix+'明天','','Shift+1')
            prefix=a.get_text()
            commit(a,'mlwkydhml','space','更新');chord('1');check(a,prefix+'更新firmware ','','cross-language')
            for word,name,symbol in [('hello','1','!'),('firmware','2','@')]:
                prefix=a.get_text();commit(a,word,'space',word+' ');chord(name)
                expected=word+'!'+' ' if name=='1' else word+' '+symbol
                check(a,prefix+expected,'','English symbol')
            commit(a,'my','space','下')
            print('Shift shortcuts and original symbols OK')
            recent_hardware(a)
        print('R5 GTK punctuation, cursor, manual whitespace OK')
    window.destroy()
    remote('Stop')
    if failures:
        raise AssertionError('GTK 編輯案例失敗：' + ', '.join(failures))


if __name__ == '__main__':
    if len(sys.argv) < 2:
        raise SystemExit('請執行 desktop/gtk-test.sh')
    probe = sys.argv[2:] == ['--probe']
    display = isolated_display(probe)
    os.environ.update(GDK_BACKEND='wayland', GTK_IM_MODULE='ibus', NO_AT_BRIDGE='1',
                      GSETTINGS_BACKEND='memory', GIO_USE_VFS='local',
                      DBUS_SYSTEM_BUS_ADDRESS=f'unix:path={display.parent}/bus')
    faulthandler.dump_traceback_later(20, exit=True)
    run(display, probe)
    faulthandler.cancel_dump_traceback_later()
