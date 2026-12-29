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
    print('PASS: extracted engine, public data, Space, Esc, Tab and Enter')
finally:
    h.close()
