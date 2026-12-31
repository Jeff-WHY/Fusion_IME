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
