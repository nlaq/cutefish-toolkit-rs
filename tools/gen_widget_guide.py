#!/usr/bin/env python3
"""Builds docs/WIDGETS_GUIDE.md from docs/WIDGETS_GUIDE.src.md by pasting the compiled snippets of
examples/guide.rs ({{snippet name}} <- `// region: name` ... `// endregion`). Run from the crate root."""
import re, pathlib
code = pathlib.Path("examples/guide.rs").read_text()
regions = {m.group(1): m.group(2).strip("\n") for m in re.finditer(r"// region: (\w+)\n(.*?)// endregion", code, re.S)}
src = pathlib.Path("docs/WIDGETS_GUIDE.src.md").read_text()
def sub(m):
    name = m.group(1)
    if name not in regions: raise SystemExit(f"missing snippet {name}")
    return "```rust\n" + regions[name] + "\n```"
out = re.sub(r"\{\{snippet (\w+)\}\}", sub, src)
header = "<!-- Generated from docs/WIDGETS_GUIDE.src.md and examples/guide.rs by tools/gen_widget_guide.py. Edit those, not this file. -->\n\n"
pathlib.Path("docs/WIDGETS_GUIDE.md").write_text(header + out)
print("snippets used:", len(re.findall(r"\{\{snippet", src)), "of", len(regions))
