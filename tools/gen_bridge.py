#!/usr/bin/env python3
"""Prints the `unsafe extern "C++"` function declarations of a cxx bridge, generated from the
free-function declarations in a shim header, so the two cannot drift apart.

    tools/gen_bridge.py src/<mod>_shim.h > decls.txt

Paste the output into the `unsafe extern "C++" { ... }` block of src/<mod>.rs after the
`include!` and the type aliases. Types it knows: View/Window/Menu/ButtonGroup-style opaque
types (any `X&` / `const X&`), scalars, rust::Str/String/Vec/Slice/Box, std::unique_ptr<X>, and
`X*` returns (emitted as `unsafe fn ... -> *mut X`). Extend `SCALARS` for more.
"""
import re
import sys

SCALARS = {
    'double': 'f64', 'float': 'f32', 'bool': 'bool',
    'int32_t': 'i32', 'uint32_t': 'u32', 'int64_t': 'i64', 'uint64_t': 'u64',
    'size_t': 'usize', 'int': 'i32', 'uint8_t': 'u8',
    'rust::Str': '&str', 'rust::String': 'String',
}


def rtype(t):
    t = t.strip()
    const = t.startswith('const ')
    t = t.replace('const ', '', 1).strip() if const else t
    ref = t.endswith('&')
    t = t.rstrip('&').strip()
    if t in SCALARS:
        return SCALARS[t]
    m = re.fullmatch(r'rust::Vec<(.+)>', t)
    if m:
        return f"Vec<{rtype(m.group(1))}>"
    m = re.fullmatch(r'rust::Slice<(?:const )?(.+)>', t)
    if m:
        return f"&[{rtype(m.group(1))}]"
    m = re.fullmatch(r'rust::Box<(\w+)>', t)
    if m:
        return f"Box<{m.group(1)}>"
    m = re.fullmatch(r'std::unique_ptr<(\w+)>', t)
    if m:
        return f"UniquePtr<{m.group(1)}>"
    if re.fullmatch(r'\w+', t) and t != 'void':
        return f"&{t}" if (ref and const) else (f"Pin<&mut {t}>" if ref else t)
    raise SystemExit(f"gen_bridge: unknown type {t!r}")


def split_args(s):
    args, depth, cur = [], 0, ''
    for ch in s:
        depth += (ch == '<') - (ch == '>')
        if ch == ',' and depth == 0:
            args.append(cur.strip())
            cur = ''
        else:
            cur += ch
    if cur.strip():
        args.append(cur.strip())
    return args


def main(path):
    text = open(path).read()
    text = re.sub(r'//.*', '', text)
    for stmt in re.findall(r'[^;{}]+\)\s*;', text):
        stmt = ' '.join(stmt.split())
        m = re.match(r'^(.+?)\s*(\*?)\s*(\w+)\((.*)\);$', stmt)
        if not m or stmt.startswith(('using ', 'struct ', '#')):
            continue
        ret, star, name, argstr = m.groups()
        ret = ret.strip()
        if ret.endswith('*'):
            ret, star = ret[:-1].strip(), '*'
        params, used = [], {}
        for i, a in enumerate(split_args(argstr)):
            parts = a.rsplit(' ', 1)
            if len(parts) == 2 and re.fullmatch(r'[A-Za-z_]\w*', parts[1]) and parts[0] != 'const':
                ty, nm = parts
            else:
                ty, nm = a, ('view' if i == 0 else f'a{i}')
            nm = {'type': 'ty', 'self': 'this'}.get(nm, nm)
            used[nm] = used.get(nm, 0) + 1
            if used[nm] > 1:
                nm = f"{nm}{used[nm]}"
            params.append(f"{nm}: {rtype(ty)}")
        if star:
            r, pre = f" -> *mut {ret}", "unsafe "
        else:
            rt = rtype(ret) if ret != 'void' else ''
            r, pre = (f" -> {rt}" if rt else ''), ''
        print(f"        {pre}fn {name}({', '.join(params)}){r};")


if __name__ == '__main__':
    main(sys.argv[1])
