from pathlib import Path
import hashlib
import re

root = Path(__file__).resolve().parents[1] / 'crates/zipeek-db-gen/data'
manifest = root / 'MANIFEST.toml'
text = manifest.read_text(encoding='utf-8')
for filename in ('categories', 'patterns', 'pattern_categories', 'relations'):
    relative = f'grammar/{filename}.csv'
    data = (root / relative).read_bytes()
    blocks = text.split('[[inputs]]')
    matches = [i for i, block in enumerate(blocks) if f'path = "{relative}"' in block]
    if len(matches) != 1:
        raise SystemExit(f'Expected exactly one manifest entry for {relative}')
    i = matches[0]
    block = blocks[i]
    block, hashes = re.subn(r'(?m)^sha256 = "[0-9a-f]{64}"$', f'sha256 = "{hashlib.sha256(data).hexdigest()}"', block, count=1)
    block, sizes = re.subn(r'(?m)^size_bytes = \d+$', f'size_bytes = {len(data)}', block, count=1)
    if hashes != 1 or sizes != 1:
        raise SystemExit(f'Missing manifest pin for {relative}')
    blocks[i] = block
    text = '[[inputs]]'.join(blocks)
manifest.write_text(text, encoding='utf-8', newline='\n')
