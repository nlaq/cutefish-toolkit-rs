#!/usr/bin/env python3
"""Generates docs/WIDGETS.md (the per-widget reference) from the crate's source.

Run from the crate root:  python3 tools/gen_widget_docs.py
Everything in the tables comes from the `pub` items and `///` comments, so keep those accurate.
"""
import re, sys, pathlib, collections

SRC = pathlib.Path("src")
FILES = ["lib", "containers", "controls", "progress", "effects", "dialogs", "popups", "images", "custom", "window", "theme", "painter", "text", "canvas", "animation", "window_controls", "bubble"]

def strip_strings(s):
    return re.sub(r'"(\\.|[^"\\])*"', '""', re.sub(r"'(\\.|[^'\\])'", "' '", s))

def match_brace(text, open_idx):
    depth = 0
    for i in range(open_idx, len(text)):
        c = text[i]
        if c == '{': depth += 1
        elif c == '}':
            depth -= 1
            if depth == 0: return i
    return len(text) - 1

def parse_fns(body):
    """Yield (doc, signature) for each pub fn at the top level of an impl body."""
    out, doc, depth = [], [], 0
    lines = body.split("\n")
    i = 0
    while i < len(lines):
        line = lines[i]
        s = line.strip()
        if depth == 0:
            if s.startswith("///"):
                doc.append(s[3:].strip()); i += 1; continue
            if s.startswith("#["):
                i += 1; continue
            m = re.match(r"pub (unsafe )?fn ", s)
            if m:
                sig = s
                j = i
                while "{" not in strip_strings(sig) and ";" not in sig and j + 1 < len(lines):
                    j += 1; sig += " " + lines[j].strip()
                sig = sig.split("{")[0].strip().rstrip(";")
                out.append((" ".join(doc), re.sub(r"\s+", " ", sig).replace("( ", "(").replace(", )", ")")))
            doc = [] if not s.startswith("///") else doc
        depth += strip_strings(line).count("{") - strip_strings(line).count("}")
        if depth < 0: depth = 0
        i += 1
    return out

def pretty(sig):
    sig = sig[len("pub "):] if sig.startswith("pub ") else sig
    sig = sig.replace("&self, ", "").replace("&self", "").replace("&mut self, ", "").replace("&mut self", "")
    sig = re.sub(r"^fn (\w+)\(\)", r"\1()", sig)
    sig = re.sub(r"^unsafe fn ", "unsafe fn ", sig)
    sig = re.sub(r"^fn ", "", sig)
    return sig

widgets = collections.OrderedDict()    # name -> dict(doc, module, ctors, methods)
common = []                            # methods on every handle
enums = collections.OrderedDict()
shared_methods = collections.defaultdict(list)

def widget(name):
    return widgets.setdefault(name, dict(doc="", module="", ctors=[], methods=[]))

for mod in FILES:
    path = SRC / f"{mod}.rs"
    text = path.read_text()
    # markers
    lines = text.split("\n")
    doc = []
    for ln in lines:
        s = ln.strip()
        if s.startswith("///"): doc.append(s[3:].strip()); continue
        m = re.match(r"pub struct (\w+)(?:<[^>]*>)?\s*(?:;|\{|\()", s)
        if m and len(m.group(1)) > 1:
            w = widget(m.group(1)); w["doc"] = " ".join(doc) if not " ".join(doc).startswith("Marker types") else ""; w["module"] = mod
        if not s.startswith("#["): doc = []
    # enums
    for m in re.finditer(r"(?:int_enum|plain_enum)!\(\s*((?:///[^\n]*\n\s*)*)(\w+)\s*\{(.*?)\}\s*\)", text, re.S):
        d = " ".join(x.strip()[3:].strip() for x in m.group(1).split("\n") if x.strip().startswith("///"))
        vs = re.findall(r"(\w+)\s*=\s*\d+", re.sub(r"///[^\n]*", "", m.group(3)))
        enums[m.group(2)] = (d, vs, mod)
    for m in re.finditer(r"((?:\s*///[^\n]*\n)*)\s*(?:#\[[^\n]*\]\n\s*)*pub enum (\w+) \{(.*?)\n\}", text, re.S):
        d = " ".join(x.strip()[3:].strip() for x in m.group(1).split("\n") if x.strip().startswith("///"))
        vs = [v for v in re.findall(r"^\s*(\w+)(?:\s*=\s*\d+)?,?\s*$", re.sub(r"///[^\n]*", "", m.group(3)), re.M)]
        vs += [v for v in re.findall(r"(\w+)\s*=\s*\d+", re.sub(r"///[^\n]*", "", m.group(3))) if v not in vs]
        if vs: enums[m.group(2)] = (d, list(dict.fromkeys(vs)), mod)
    # impl blocks
    for m in re.finditer(r"^(impl_handle!\s*\{\s*\[([^\]]*)\]\s*\{|impl(?:<[^>]*>)?\s+(?:Handle<([^>]*(?:<[^>]*>)?)>|(\w+))\s*\{)", text, re.M):
        open_idx = text.index("{", m.start()) if m.group(2) is None else text.index("{", text.index("]", m.start()))
        close = match_brace(text, open_idx)
        body = text[open_idx + 1:close]
        fns = parse_fns(body)
        if m.group(2) is not None:
            targets = [t.strip().split("::")[-1] for t in m.group(2).split(",")]
            for t in targets:
                widget(t)["methods"] += fns
                if not widget(t)["module"]: widget(t)["module"] = mod
        elif m.group(3) is not None:
            tgt = m.group(3).strip()
            if re.fullmatch(r"\w+", tgt) and tgt not in ("K",):
                w = widget(tgt); w["methods"] += fns
                if not w["module"]: w["module"] = mod
            else:  # Handle<K> (any) or Handle<K: Container> blocks
                head = text[m.start():open_idx]
                if "Container" in head:
                    for doc_, sig in fns:
                        r = re.search(r"-> Handle<(\w+)>", sig)
                        if r: widget(r.group(1))["ctors"].append((doc_, sig))
                        else: shared_methods["container"].append((doc_, sig))
                else:
                    common += [(d, s, mod) for d, s in fns]
    for m in re.finditer(r"impl (\w+) \{", text):
        pass
    # constructors defined as `impl X { pub fn new(..) -> Root<X> }`
    for m in re.finditer(r"^impl(?:<[^>]*>)? (\w+)(?:<[^>]*>)? \{", text, re.M):
        name = m.group(1)
        if name not in widgets or name in ("Handle",): continue
        open_idx = text.index("{", m.start()); close = match_brace(text, open_idx)
        for d, sig in parse_fns(text[open_idx + 1:close]):
            if re.search(r"-> Root<" + name + ">", sig) or ("self" not in sig.split("(")[1].split(")")[0] and not re.search(r"-> Handle<", sig)):
                widget(name)["ctors"].append((d, sig))
            else:
                widget(name)["methods"].append((d, sig))
    # root_new! macros
    for m in re.finditer(r"^\s*(\w+) => ffi::make\((\d+), [^)]*\);", text, re.M):
        widget(m.group(1))["ctors"].append(("A free-standing tree root.", f"pub fn new() -> Root<{m.group(1)}>"))

for k in [k for k in widgets if len(k) < 2]: del widgets[k]
for d in widgets.values():
    d["ctors"] = list(dict.fromkeys(d["ctors"])); d["methods"] = list(dict.fromkeys(d["methods"]))

def esc(s): return s.replace("|", "\\|")

out = []
w = out.append
w("# Widget and type reference\n")
w("> Generated by `tools/gen_widget_docs.py` from the crate's public items and doc comments. Do not edit by hand;")
w("> fix the `///` comment in the source and regenerate. Hand-written examples live in `docs/WIDGETS_GUIDE.md`.\n")
w("How to read this: *Create* lines show how to get a handle (`parent.label(..)` adds a child to a container handle, "
  "`X::new()` makes a free-standing `Root<X>`). *Methods* are on the handle returned. Every handle also has the "
  "[common view methods](#common-view-methods). All lengths are logical pixels.\n")

# ToC by module
bymod = collections.OrderedDict()
for name, d in widgets.items():
    if d["ctors"] or d["methods"]:
        bymod.setdefault(d["module"] or "other", []).append(name)
titles = {"lib":"Core","containers":"Containers and layout","controls":"Controls","progress":"Progress","effects":"Effects",
          "dialogs":"Dialogs, toasts, status items","popups":"Popups, drag and drop","images":"Images","custom":"Custom views","window":"Window, App, Menu","theme":"Theme","painter":"Drawing","text":"Text","canvas":"Canvas2D","animation":"Animation","window_controls":"Window controls","bubble":"Bubble shape","other":"Other"}
w("## Contents\n")
for mod, names in bymod.items():
    w(f"- **{titles.get(mod, mod)}**: " + ", ".join(f"[{n}](#{n.lower()})" for n in names))
w("- [Common view methods](#common-view-methods) · [Container methods](#container-methods) · [Enums](#enums)\n")

def emit_methods(ms, indent=""):
    for d, sig in ms:
        w(f"- `{esc(pretty(sig))}`" + (f": {d}" if d else ""))

for mod, names in bymod.items():
    w(f"\n---\n\n## {titles.get(mod, mod)}\n")
    for n in names:
        d = widgets[n]
        w(f"### {n}\n")
        if d["doc"]: w(d["doc"] + "\n")
        if d["ctors"]:
            w("**Create**\n")
            emit_methods(d["ctors"]); w("")
        if d["methods"]:
            w("**Methods**\n")
            emit_methods(d["methods"]); w("")

w("\n---\n\n## Common view methods\n")
w("Available on every `Handle<K>`.\n")
seen = set()
for d, s, mod in common:
    if s in seen: continue
    seen.add(s)
    w(f"- `{esc(pretty(s))}`" + (f": {d}" if d else ""))
w("\n## Container methods\n")
w("Available on handles of views that hold children (`Column`, `Row`, layouts, grids), besides the typed constructors listed "
  "under each widget.\n")
emit_methods(shared_methods["container"])
w("\n## Enums\n")
for n, (d, vs, mod) in sorted(enums.items()):
    w(f"- **{n}** ({mod}): " + ", ".join(f"`{n}::{v}`" for v in vs) + (f". {d}" if d else ""))
pathlib.Path("docs/WIDGETS.md").write_text("\n".join(out) + "\n")
print("widgets:", sum(1 for d in widgets.values() if d['ctors'] or d['methods']), "methods:", sum(len(d['methods']) for d in widgets.values()), "enums:", len(enums))
