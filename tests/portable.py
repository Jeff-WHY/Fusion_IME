"""在另一個工作目錄啟動解壓後的原生執行檔，核對公開測試輸入。"""
import os
from pathlib import Path
import subprocess
import sys

folder = Path(sys.argv[1]).resolve()
exe = folder / ('keyboard.exe' if os.name == 'nt' else 'keyboard')
if os.name != 'nt':
    exe.chmod(0o755)
commands = ['mwyl', 'mwsl', 'wirm', 'wmgi', 'zb', 'bkzzf', 'abmkgi', 'neccessay',
            'neccessary', 'funciotnal', ':keys Esc anmk 2 gi Space',
            ':keys Esc functoin Tab', ':keys Esc functoin Enter', ':q']
expected = ['1. 面', '1. 面', '1. 國\n2. 国', '1. 国', '= 明 日月 (AB)',
            '= 鷄 月大竹日火 (BKHAF)', '1. 明天去', '1. necessary', '1. necessary',
            '1. functional', 'commit: "明天"', 'commit: "function "', 'commit: "functoin"']

def check(args):
    result = subprocess.run(args, input='\n'.join(commands)+'\n', encoding='utf-8',
                            stdout=subprocess.PIPE, check=True, timeout=90)
    parts = result.stdout.split('輸入> ')[1:]
    assert len(parts) == len(commands), result.stdout
    for code, text, part in zip(commands, expected, parts):
        assert text in part, (code, part)
    assert 'commit: "去"' in parts[10]
    print('PASS:', args, len(expected), 'queries/replays')

check([exe])
if os.name == 'nt':
    # Keep the setup confirmation separate: a console may read ahead on piped stdin.
    (folder / 'data' / 'OpenCC_STCharacters.txt').rename(folder / 'st-backup.txt')
    subprocess.run([exe, 'dictionaries', 'setup'], input=b'y\n', check=True, timeout=340)
    assert (folder / 'data' / 'OpenCC_STCharacters.txt').is_file()
    check(['cmd.exe', '/d', '/c', folder / 'Start.cmd'])
else:
    check(['sh', folder / 'Start.sh'])
