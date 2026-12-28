"""離線對照碼表與詞頻。參數為依 sources.tsv 備妥的資料夾。"""
import hashlib
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
for row in Path(__file__).with_name('sources.tsv').read_text().splitlines():
    name, digest, url = row.split('\t')
    if hashlib.sha256((root / name).read_bytes()).hexdigest() != digest:
        raise ValueError(f'版本不同：{name}，請先確認資料變更')


def rows(name):
    with (root / name).open(encoding='utf-8-sig') as f:
        for line in f:
            if not line.startswith('#') and len(line.split()) >= 2:
                yield line.split()[:2]


def table(name, *, generation):
    pairs = set()
    # 只支援清單鎖定的兩種原檔。通用 split()/strip() 會吃掉 zxaa 的 U+3000。
    with (root / name).open(encoding='utf-8-sig') as f:
        header = '[DATA]' if generation == 3 else '漢字\t倉頡碼\t標註'
        for line in f:
            if line.rstrip('\r\n') == header:
                break
        else:
            raise ValueError(f'{name}: 找不到資料區')
        for line in f:
            line = line.rstrip('\r\n')
            if generation == 3:
                code, char = re.split(r'[ \t]+', line, maxsplit=1)
            else:
                if line.startswith('---'):
                    continue
                char, code, *_ = line.split('\t')
            if len(char) != 1 or not re.fullmatch('[a-z]+', code):
                raise ValueError(f'{name}: 未識別的碼表列 {line!r}')
            pairs.add((code, char))
    return pairs


cj3 = table('Cangjie3-Plus_cj3.txt', generation=3)
cj5 = table('Cangjie5_Cangjie5_HK.txt', generation=5)
all_codes = cj3 | cj5
for name, pairs in [('CJ3', cj3), ('CJ5', cj5), ('union', all_codes)]:
    print(name, 'pairs/chars/contains-z/long', len(pairs), len({c for _, c in pairs}),
          sum('z' in k for k, _ in pairs), sum(len(k) > 5 for k, _ in pairs))
    print(sorted((k, c) for k, c in pairs if c in '明天去鷄雞國国面\u3000'))

print('literal zb', sorted(c for k, c in all_codes if k == 'zb'))

weights = {k: int(v) for k, v in rows('rime-essay_essay.txt') if v.isdecimal()}
hk = {k for k, _ in rows('rime-cantonese_jyut6ping3.words.dict.yaml')}
print('HK only', sorted(set('明天 聽日 返學 唔該 今日 香港'.split()) & hk - weights.keys()))
for q in 'zb azc bkzzf wirm wmgi abmk anmk'.split():
    hits = set()
    loose = set()
    for code, char in all_codes:
        if len(code) != len(q) or 'z' in code:
            continue
        errors = sum(a != 'z' and a != b for a, b in zip(q, code))
        if errors == 0:
            hits.add(char)
        if errors <= 1:
            loose.add(char)
    print(q, len(hits), len(loose), sorted(hits, key=lambda x: (-weights.get(x, 0), x))[:5])

freq = {k: int(v) for k, v in rows('SymSpell_frequency_dictionary_en_82_765.txt')}

def one_edit(s):
    for i in range(len(s) + 1):
        left, right = s[:i], s[i:]
        for c in 'abcdefghijklmnopqrstuvwxyz':
            yield left + c + right
            if right:
                yield left + c + right[1:]
        if right:
            yield left + right[1:]
        if len(right) >= 2:
            yield left + right[1] + right[0] + right[2:]

for q in 'wirm wmgi functoin teh algorethm firmwera keybord'.split():
    near = set(one_edit(q)) & freq.keys() - {q}
    print(q, 'exact', q in freq, 'one edit', sorted(near, key=lambda x: (-freq[x], x))[:6])

for name, chars in [('ST', '国发后'), ('TS', '國髮儘鷄雞')]:
    for line in (root / f'OpenCC_{name}Characters.txt').read_text().splitlines():
        if line.split('\t')[0] in set(chars):
            print(name, line)
