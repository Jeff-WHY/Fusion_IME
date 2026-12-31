"""Public-data check of the exact extracted Rust binary. No TSF registration."""
from pathlib import Path
import replay

replay.EXE = Path('engine.exe').resolve()
h = replay.Host('--public', Path('data').resolve())
try:
    h.hello()
    h.focus()
    assert h.type('a', 'b')[17] == '明'
    h.type('Space', 'a', 'b', 'Esc')
    assert h.document[1] == '明'
    h.type(*'functoin', 'Tab')
    assert h.document[1] == '明function '
    h.type(*'functoin', 'Enter')
    assert h.document[1] == '明function functoin'
    h.focus()
    h.type(*'hello')
    f = h.call('Key','Space')
    assert h.apply(f,lost=True)
    menu = h.call('Applied', f[14])
    assert menu[7:13] == ['Prediction',f[14],menu[9],'1','0','world']
    assert h.call('Predict',f[14],menu[9],'Shift',1)==['Reject']
    assert h.apply(h.call('Predict', f[14],menu[9],'Tab',1))
    assert h.document[h.epoch]=='hello world '
    h.focus()
    h.type(*'mlwkydhml')
    f = h.call('Key','Space')
    assert f[15]=='更新' and h.apply(f,lost=True)
    menu = h.call('Applied',f[14])
    assert menu[12]=='firmware' and int(menu[11]) & 1
    assert h.apply(h.call('Predict',f[14],menu[9],'Shift',1))
    assert h.document[h.epoch]=='更新firmware '
    h.focus()
    h.type('a','b')
    f=h.call('Key','Space')
    assert h.apply(f,lost=True)
    menu=h.call('Applied',f[14])
    assert h.apply(h.call('Predict',f[14],menu[9],'Shift',1))
    assert h.document[h.epoch]=='明天'
    print('PASS: public predictions after ACK: hello/world and update/firmware')
    print('PASS: extracted engine, public data, Space, Esc, Tab and Enter')
finally:
    h.close()

# Exercise options from the packaged filename in disposable copies only.
import shutil, tempfile
with tempfile.TemporaryDirectory() as tmp:
    replay.EXE = Path(tmp) / replay.EXE.name
    shutil.copyfile(Path('engine.exe'),replay.EXE)
    replay.EXE.chmod(0o700)
    for scope in ['chinese_only','all_languages']:
        for shortcut in ['shift','none']:
            for tab in ['true','false']:
                (Path(tmp)/'prediction.conf').write_text(
                    f'prediction.shortcut_scope={scope}\nprediction.shortcut={shortcut}\nprediction.tab={tab}\n',encoding='ascii')
                h=replay.Host()
                try:
                    h.hello();h.focus();h.type(*'hello')
                    frame=h.call('Key','Space');assert h.apply(frame,lost=True)
                    ack=h.call('Applied',frame[14])
                    permitted=scope=='all_languages' and shortcut=='shift'
                    assert ack[10:12]==[str(int(tab=='true')),str(int(permitted))]
                    if not permitted: assert h.call('Predict',frame[14],ack[9],'Shift',1)==['Reject']
                    if tab=='false': assert h.call('Predict',frame[14],ack[9],'Tab',1)==['Reject']
                    if permitted or tab=='true':
                        assert h.apply(h.call('Predict',frame[14],ack[9],'Shift' if permitted else 'Tab',1))
                        assert h.document[1]=='hello world '
                finally:
                    h.close()
print('PASS: eight file-based prediction configurations')
