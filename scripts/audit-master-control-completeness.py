"""Read-only completeness audit of the unified master; never execute source examples."""
from pathlib import Path
import hashlib
import json
import re

root = Path(__file__).resolve().parents[1]
master_path = root / 'docs/MASTER_CONTROL_PLAN.md'
master_bytes = master_path.read_bytes()
master = master_bytes.decode('utf-8-sig').replace('\r\n', '\n')
sources = sorted((root / 'docs/requirements/mobile-first-20261005').glob('*.md'))
bible = sorted((root / 'docs/bible-v2.7-full/docs').glob('*.md'))
records = []
for kind, paths in [('new_source', sources), ('bible', bible)]:
    for path in paths:
        raw = path.read_bytes()
        normalized = raw.decode('utf-8-sig').replace('\r\n', '\n').rstrip()
        records.append({'kind': kind, 'path': path.relative_to(root).as_posix(),
                        'bytes': len(raw), 'sha256': hashlib.sha256(raw).hexdigest(),
                        'complete_text_present': normalized in master})

# Ignore archival source text blocks when checking executable-body links/sections.
body = master.split('<a id="appendix-a"></a>')[0]
anchors = set(re.findall(r'<a id="([^"]+)"></a>', master))
broken = []
for target in re.findall(r'\]\(([^)]+)\)', body):
    if target.startswith(('http://', 'https://')):
        continue
    file_name, _, fragment = target.partition('#')
    if not file_name:
        if fragment not in anchors:
            broken.append(target)
    elif not (master_path.parent / file_name).exists():
        broken.append(target)

required_anchors = [f'mc-{i:02}' for i in range(19)]
mc15 = body.split('<a id="mc-15"></a>')[1].split('<a id="mc-16"></a>')[0]
g_rows = re.findall(r'^\| (G\d{2}) ', mc15, re.M)
ai = body.split('<a id="mc-17"></a>')[1].split('<a id="mc-18"></a>')[0]
ai_headings = re.findall(r'^### (\d+)\.', ai, re.M)
result = {
    'schema': 1, 'date': '2026-10-05', 'kind': 'documentation-only',
    'master': 'docs/MASTER_CONTROL_PLAN.md', 'master_bytes': len(master_bytes),
    'master_sha256': hashlib.sha256(master_bytes).hexdigest(),
    'new_source_count': len(sources), 'bible_chapter_count': len(bible),
    'source_records': records, 'missing_mc_anchors': [a for a in required_anchors if a not in anchors],
    'g01_g24_rows': g_rows, 'ai_decision_sections': ai_headings, 'broken_body_links': broken,
    'all_source_text_present': all(r['complete_text_present'] for r in records),
    'product_execution': False,
}
result['passed'] = (len(sources) == 3 and len(bible) == 31
                    and result['all_source_text_present'] and not broken
                    and not result['missing_mc_anchors']
                    and g_rows == [f'G{i:02}' for i in range(1, 25)]
                    and ai_headings == [str(i) for i in range(1, 11)])
print(json.dumps(result, ensure_ascii=False, indent=2))
raise SystemExit(0 if result['passed'] else 1)
