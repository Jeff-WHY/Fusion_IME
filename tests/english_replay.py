"""純英文首次盲打對照；在根目錄執行。只使用公開字表與合成錯拼。"""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory
import os
import re
import subprocess


def samples():
    table = Path('data/SymSpell_frequency_dictionary_en_82_765.txt')
    words = [line.split()[0] for line in table.read_text(encoding='utf-8-sig').splitlines()
             if re.fullmatch('[a-z]+', line.split()[0])]
    known = set(words)
    for w in words[:1000]:
        yield 'common', w, w
    for w in words[:100]:
        for variant in [w.upper(), w.title(), w[:1] + w[1:].upper()]:
            yield 'case', variant, variant
    for w in '''OpenAI ChatGPT GitHub GitLab JavaScript TypeScript Python Rust Linux Ubuntu Docker
        Kubernetes Redis PostgreSQL SQLite React Vue npm pip cargo sudo grep curl ssh git vim bash
        API CPU GPU HTTP HTTPS URL HTML CSS JSON XML SQL TCP UDP DNS USB RAM SSD JWT OAuth iOS macOS
        iPhone eBay WiFi camelCase getUserID localhost async await const enum bool struct printf
        malloc nullptr backend frontend websocket markdown regex vscode vscodeServer'''.split():
        yield 'tech', w, w
    for pair in '''teh:the adn:and thier:their recieve:receive seperate:separate neccessary:necessary
        neccessay:necessary functoin:function funciotnal:functional helllo:hello wrold:world
        becuase:because wierd:weird langauge:language adress:address defintely:definitely'''.split():
        typo, target = pair.split(':')
        yield 'manual', typo, target
    for w in [w for w in words if len(w) >= 5][:150]:
        i = len(w) // 2
        for group, typo in [('swap', w[:i] + w[i:i+2][::-1] + w[i+2:]),
                            ('drop', w[:i] + w[i+1:]), ('dup', w[:i] + w[i] + w[i:]),
                            ('first', 'q' + w[1:])]:
            if typo not in known:
                yield group, typo, w


def replay(profile):
    config = profile / 'english.conf'
    config.write_text('language.zh=false\n')
    cases = list(samples())
    commands = ''.join(f':keys Esc {" ".join(q)}\n:keys Space\n:keys {" ".join(q)} Enter\n'
                       for _, q, _ in cases)
    env = dict(os.environ, HOME=str(profile))
    result = subprocess.run(['target/release/keyboard', 'interactive', '--data', 'data', '--config', str(config)],
                            input=commands + ':q\n', encoding='utf-8', stdout=subprocess.PIPE,
                            check=True, timeout=180, env=env)
    turns = result.stdout.split('輸入> ')[1:-1]
    assert len(turns) == len(cases) * 3
    passed, counts = Counter(), Counter()
    for i, (group, q, expected) in enumerate(cases):
        _, selected, raw = turns[3*i:3*i+3]
        assert f'commit: "{q}", learn: false, pass: {str(q.isupper()).lower()}' in raw, q
        text = re.search('commit: "([^"]*)"', selected)[1] + (' ' if 'pass: true' in selected else '')
        counts[group] += 1
        passed[group] += text == expected + ' '
    for group in counts:
        print(group, passed[group], '/', counts[group])
    print('Space', sum(passed.values()), '/', len(cases), 'Enter', len(cases))
    for group in ['common', 'case', 'manual', 'swap', 'dup']:
        assert passed[group] == counts[group], group


if __name__ == '__main__':
    with TemporaryDirectory() as root:
        replay(Path(root))
