"""Check bilingual guides and their links in each extracted artifact, offline."""
from pathlib import Path
import re
import sys

source = Path(__file__).resolve().parents[1]
folder = Path(sys.argv[1])
for name in ('USER_GUIDE','RECOVERY'):
    counts = []
    for suffix in ('.md','.en.md'):
        file = name + suffix
        text = (folder / file).read_text(encoding='utf-8')
        assert text == (source / file).read_text(encoding='utf-8'), file
        for link in re.findall(r'\]\(([^)]+)\)',text):
            assert Path(link).name == link and (folder / link).is_file(), (file,link)
        counts.append((text.count('\n## '),text.count('\n|'),len(re.findall(r'^\d+\. ',text,re.M))))
    assert counts[0]==counts[1],(name,counts)
print('PASS: matching offline bilingual guides and local links')
