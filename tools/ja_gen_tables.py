"""Generate src/ja_tables.rs from Open JTalk 1.11 UTF-8 rule headers."""
import re, sys
SRC = sys.argv[1]; OUT = sys.argv[2]
files = [
    ("text2mecab/text2mecab_rule_utf_8.h", "T2M", ["text2mecab_conv_list"]),
    ("njd_set_pronunciation/njd_set_pronunciation_rule_utf_8.h", "PRON", None),
    ("njd_set_digit/njd_set_digit_rule_utf_8.h", "DIGIT", None),
    ("jpcommon/jpcommon_rule_utf_8.h", "JPC", ["jpcommon_mora_list"]),
]
STR = r'"((?:[^"\\]|\\.)*)"'
def unesc(s): return s.replace('\\"', '"').replace('\\\\', '\\')
def rs(s): return '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'
# Counters whose class in Open JTalk gives a wrong form (sources in docs/results/ja.md): 三件 サンケン, not サンゲン; 八棟 ハチムネ, 十棟 ジュームネ, no
# geminate before ム; 一箱 ヒトハコ, not ヒトパコ; 一組 イチクミ, not イックミ.
CLASS = "njd_set_digit_rule_numerative_class"
DROP = {"1H": ["棟"], "1G": ["棟", "組"], "2C": ["箱"], "2E": ["件"]}
ADD = {"1I": ["組"], "2D": ["箱"]}
out = ["// Generated from the UTF-8 rule headers of Open JTalk 1.11 (r9y9/open_jtalk), modified BSD licence:",
       "// Copyright (c) 2008-2016 Nagoya Institute of Technology, Department of Computer Science. See NOTICE.",
       "// Regenerate with tools/ja_gen_tables.py; do not edit by hand.", "#![allow(dead_code)]", ""]
for path, prefix, only in files:
    txt = open(f"{SRC}/{path}", encoding="utf-8").read()
    txt = re.sub(r"/\*.*?\*/", "", txt, flags=re.S)
    if only is None:
        for m in re.finditer(r'#define\s+(\w+)\s+' + STR, txt):
            out.append(f"pub const {m.group(1)}: &str = {rs(unesc(m.group(2)))};")
    for m in re.finditer(r'static const char \*(\w+)\[\]\s*=\s*\{(.*?)\};', txt, flags=re.S):
        name, body = m.group(1), m.group(2)
        if only is not None and name not in only: continue
        items = []
        for t in re.finditer(STR + r'|NULL', body):
            if t.group(0) == "NULL": items.append(None)
            else: items.append(unesc(t.group(1)))
        # arrays end at the first NULL (the C loops stop there); jpcommon_mora_list uses NULL as a value -> ""
        if name == "jpcommon_mora_list":
            items = items[:len(items) - len(items) % 3] if items[-1] is not None else items
            while items and all(x is None for x in items[-3:]): items = items[:-3]
            vals = ["" if x is None else x for x in items]
        else:
            vals = items[:items.index(None)] if None in items else items
        if name.startswith(CLASS):
            k = name[len(CLASS):].upper()
            vals = [v for v in vals if v not in DROP.get(k, [])] + ADD.get(k, [])
        out.append(f"pub static {name.upper()}: &[&str] = &[" + ", ".join(rs(v) for v in vals) + "];")
    out.append("")
open(OUT, "w", encoding="utf-8").write("\n".join(out))
