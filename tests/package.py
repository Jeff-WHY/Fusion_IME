"""Exact package inventory and notice bytes. Run before populating any data."""
from pathlib import Path
import sys
import re
root = Path(sys.argv[1])
files = {p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file()}
assert not any(p.is_symlink() for p in root.rglob('*'))
docs = {'LICENSE', 'research/sources.tsv'}
docs.update(name+ext for name in ('THIRD_PARTY_NOTICES','LICENSING','DICTIONARY_SOURCES') for ext in ('.md','.en.md'))
docs.update('LICENSES/'+line for line in Path('packaging/licenses.list').read_text().splitlines())
if (root/'usr').is_dir():
    doc = root/'usr/share/doc/ibus-keyboard-test'
    expected = {'usr/share/doc/ibus-keyboard-test/'+p for p in docs|{'copyright'}}
    expected.update(['usr/bin/fusion-setup', 'usr/lib/ibus-keyboard-test/keyboard',
                     'usr/lib/ibus-keyboard-test/research/sources.tsv','usr/libexec/keyboard-test',
                     'usr/libexec/keyboard-test-engine','usr/share/ibus/component/keyboard-test.xml'])
    assert (doc/'copyright').read_bytes().startswith(Path('LICENSE').read_bytes())
    assert (root/'usr/lib/ibus-keyboard-test/research/sources.tsv').read_bytes()==Path('research/sources.tsv').read_bytes()
else:
    doc = root
    expected = docs | {'policy.conf','Download.ps1','TESTING.md','TESTING.en.md'}
    expected |= {'keyboard.exe','Start.cmd'} if (root/'keyboard.exe').exists() else {'keyboard','Start.sh'}
    for guide in ('TESTING.md', 'TESTING.en.md'):
        assert (root/guide).read_bytes() == (Path('docs/install')/guide).read_bytes()
    assert (root/'Download.ps1').read_bytes()==Path('packaging/Download.ps1').read_bytes()
    assert (root/'policy.conf').read_bytes()==Path('policy.conf').read_bytes()
assert files == expected, files ^ expected
for p in docs:
    assert (doc/p).read_bytes() == Path(p).read_bytes(), p
for page in doc.glob('*.md'):
    for link in re.findall(r'\]\(([^)]+)\)', page.read_text(encoding='utf-8')):
        if not link.startswith(('https://','http://','#')):
            assert (doc/link.split('#')[0]).exists(), (page,link)
print('PASS: clean inventory, notices and offline links', len(files))
