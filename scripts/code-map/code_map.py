"""Mapa do código: para cada arquivo .rs, o que ele faz (o comentário `//!`
do topo) e cada item (função, tipo, impl, constante) com as linhas onde está
e a primeira frase do comentário `///` dele. Sai em Markdown, um arquivo por
pasta de código (crate), mais um índice.

Uso: python code_map.py <raiz do repositório> <pasta de saída> [commit]
"""

import re
import sys
from pathlib import Path

ITEM = re.compile(
    r"^(?P<ind>(?:    )?)(?:pub(?:\([a-z]+\))? )?(?:unsafe )?(?:async )?"
    r"(?P<kind>fn|struct|enum|trait|impl|const|static|mod|type|macro_rules!)\s*"
    r"(?P<rest>.*)$"
)


def strip_code(line):
    """A linha sem strings, caracteres e comentários (para contar chaves)."""
    line = re.sub(r'"(?:\\.|[^"\\])*"', '""', line)
    line = re.sub(r"'(?:\\.|[^'\\])'", "''", line)
    return line.split("//")[0]


def block_end(lines, start):
    """Última linha (índice) do item que começa em `start`."""
    depth = 0
    opened = False
    for i in range(start, len(lines)):
        code = strip_code(lines[i])
        for ch in code:
            if ch == "{":
                depth += 1
                opened = True
            elif ch == "}":
                depth -= 1
        if opened and depth <= 0:
            return i
        if not opened and code.rstrip().endswith(";"):
            return i
    return len(lines) - 1


def first_sentence(doc):
    text = " ".join(d.strip() for d in doc).strip()
    if not text:
        return ""
    m = re.match(r"(.+?[.!?])(\s|$)", text)
    s = m.group(1) if m else text.rstrip(":")
    return s if len(s) <= 220 else s[:217] + "…"


def obvious(kind, name):
    """Descrição dos itens óbvios que não têm comentário."""
    m = re.match(r"impl(?:<[^>]*>)? (\S+) for (\S+)", name)
    if m:
        trait, ty = m.group(1), m.group(2)
        if trait == "Default":
            return f"Valores padrão de `{ty}`."
        return f"`{trait}` para `{ty}`."
    if kind == "impl":
        return f"Métodos de `{name[5:]}`."
    if kind == "fn" and name == "default":
        return "Valores padrão."
    if kind == "fn" and name == "parse":
        return "Lê o valor guardado na configuração."
    if kind == "fn" and name == "new":
        return "Cria."
    if kind == "mod" and name not in ("tests",):
        return f"Módulo `{name}`."
    return ""


def name_of(kind, rest):
    if kind == "impl":
        head = rest.split("{")[0].strip()
        return "impl " + re.sub(r"\s+", " ", head)
    m = re.match(r"([A-Za-z_][A-Za-z0-9_]*)", rest)
    return (m.group(1) if m else rest.split()[0]) if rest else kind


def items(path):
    lines = path.read_text(encoding="utf-8").split("\n")
    module_doc = []
    for line in lines:
        if line.startswith("//!"):
            module_doc.append(line[3:])
        elif line.strip() == "" and not module_doc:
            continue
        else:
            break
    out = []
    doc = []
    i = 0
    test_mod = False
    while i < len(lines):
        line = lines[i]
        stripped = line.strip()
        if stripped.startswith("///"):
            doc.append(stripped[3:])
            i += 1
            continue
        if stripped.startswith("#[cfg(test)]"):
            test_mod = True
            i += 1
            continue
        if stripped.startswith("#[") or stripped.startswith("//"):
            i += 1
            continue
        m = ITEM.match(line)
        if m:
            kind = m.group("kind")
            depth = 1 if m.group("ind") else 0
            end = block_end(lines, i)
            name = name_of(kind, m.group("rest"))
            if test_mod and kind == "mod":
                out.append((depth, "mod", name, i + 1, end + 1, "testes"))
                i = end + 1
                test_mod = False
                doc = []
                continue
            what = first_sentence(doc) or obvious(kind, name)
            out.append((depth, kind, name, i + 1, end + 1, what))
            # Dentro de impl/trait, os métodos aparecem um nível abaixo.
            if kind in ("impl", "trait") or (kind == "mod" and end > i):
                i += 1
            else:
                i = end + 1
            doc = []
            test_mod = False
            continue
        if stripped:
            doc = []
        i += 1
    return first_sentence(module_doc), len(lines), out


def main():
    root = Path(sys.argv[1])
    out_dir = Path(sys.argv[2])
    commit = sys.argv[3] if len(sys.argv) > 3 else ""
    out_dir.mkdir(parents=True, exist_ok=True)
    groups = {}
    for f in sorted(root.rglob("*.rs")):
        rel = f.relative_to(root).as_posix()
        if rel.startswith("target/") or "/target/" in rel:
            continue
        parts = rel.split("/")
        group = "/".join(parts[:2]) if parts[0] in ("crates", "tools") else parts[0]
        groups.setdefault(group, []).append((rel, f))
    index = []
    for group, files in groups.items():
        name = group.replace("/", "-")
        md = [f"# Mapa do código — `{group}`", ""]
        if commit:
            md += [f"Gerado do commit `{commit}`. As linhas valem para esse commit.", ""]
        total = 0
        for rel, f in files:
            purpose, n, its = items(f)
            total += n
            md += [f"## `{rel}` — {n} linhas", ""]
            if purpose:
                md += [purpose, ""]
            if its:
                md += ["| Linhas | Item | O que faz |", "|---|---|---|"]
                for depth, kind, item, a, b, what in its:
                    label = f"`{item}`" if kind in ("impl",) else f"{kind} `{item}`"
                    label = ("↳ " if depth else "") + label
                    what = what.replace("|", "\\|")
                    md.append(f"| {a}–{b} | {label} | {what} |")
                md.append("")
        (out_dir / f"{name}.md").write_text("\n".join(md), encoding="utf-8")
        index.append((group, name, len(files), total))
    lines = ["| Parte | Arquivos | Linhas |", "|---|---|---|"]
    for group, name, nf, total in index:
        lines.append(f"| [[{name}\\|{group}]] | {nf} | {total} |")
    (out_dir / "_indice.md").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
