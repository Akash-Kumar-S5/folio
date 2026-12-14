#!/usr/bin/env python3
"""Inspect font resources on every page of one or more PDF files.

Standard-library only. Run with:
    python3 -I scripts/fontcheck.py path/to/file.pdf [...]
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import zlib
from pathlib import Path
from typing import Any


SUBSET_RE = re.compile(rb"^([A-Z]{6})\+(.+)$")


class Ref:
    __slots__ = ("num", "gen")

    def __init__(self, num: int, gen: int) -> None:
        self.num = num
        self.gen = gen

    def __repr__(self) -> str:
        return f"Ref({self.num}, {self.gen})"


class Name:
    __slots__ = ("value",)

    def __init__(self, value: bytes) -> None:
        self.value = value

    def text(self) -> str:
        return self.value.decode("latin1")

    def __repr__(self) -> str:
        return f"/{self.text()}"


class StreamObj:
    __slots__ = ("dict", "raw", "decoded")

    def __init__(self, d: dict[str, Any], raw: bytes) -> None:
        self.dict = d
        self.raw = raw
        self.decoded: bytes | None = None

    def data(self) -> bytes:
        if self.decoded is not None:
            return self.decoded
        filt = self.dict.get("Filter")
        filters: list[str] = []
        if isinstance(filt, Name):
            filters = [filt.text()]
        elif isinstance(filt, list):
            filters = [f.text() for f in filt if isinstance(f, Name)]

        out = self.raw
        for idx, flt in enumerate(filters):
            if flt in ("FlateDecode", "Fl"):
                out = zlib.decompress(out)
                parms = self.dict.get("DecodeParms")
                if isinstance(parms, list) and idx < len(parms):
                    parms = parms[idx]
                if isinstance(parms, dict):
                    out = apply_flate_predictor(out, parms)
            else:
                # Return what we have so far if an unsupported filter appears
                break
        self.decoded = out
        return out


def apply_flate_predictor(data: bytes, parms: dict[str, Any]) -> bytes:
    predictor = int(parms.get("Predictor", 1) or 1)
    if predictor <= 1:
        return data
    columns = int(parms.get("Columns", 1) or 1)
    colors = int(parms.get("Colors", 1) or 1)
    bpc = int(parms.get("BitsPerComponent", 8) or 8)
    if predictor >= 10:
        bpp = max(1, (colors * bpc + 7) // 8)
        row_bytes = (columns * colors * bpc + 7) // 8
        stride = row_bytes + 1
        if stride <= 1 or len(data) % stride != 0:
            # Handle truncated trailing bytes gracefully
            rows = len(data) // stride
        else:
            rows = len(data) // stride
        out = bytearray()
        prev = bytearray(row_bytes)
        for r in range(rows):
            row = data[r * stride : (r + 1) * stride]
            if len(row) < stride:
                break
            filt = row[0]
            cur = bytearray(row[1:])
            if filt == 0:
                pass
            elif filt == 1:
                for i in range(bpp, row_bytes):
                    cur[i] = (cur[i] + cur[i - bpp]) & 0xFF
            elif filt == 2:
                for i in range(row_bytes):
                    cur[i] = (cur[i] + prev[i]) & 0xFF
            elif filt == 3:
                for i in range(row_bytes):
                    left = cur[i - bpp] if i >= bpp else 0
                    cur[i] = (cur[i] + ((left + prev[i]) // 2)) & 0xFF
            elif filt == 4:
                for i in range(row_bytes):
                    a = cur[i - bpp] if i >= bpp else 0
                    b = prev[i]
                    c = prev[i - bpp] if i >= bpp else 0
                    cur[i] = (cur[i] + paeth(a, b, c)) & 0xFF
            out.extend(cur)
            prev = cur
        return bytes(out)
    return data


def paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa = abs(p - a)
    pb = abs(p - b)
    pc = abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


class PdfParser:
    def __init__(self, raw: bytes) -> None:
        self.raw = raw
        self.objects: dict[int, Any] = {}
        self.xref: dict[int, tuple[str, int, int]] = {}
        self.trailer: dict[str, Any] = {}
        self._objstm_cache: dict[int, dict[int, Any]] = {}
        self._load_xref()

    def _skip_ws_comments(self, pos: int) -> int:
        n = len(self.raw)
        while pos < n:
            b = self.raw[pos]
            if b in b" \t\r\n\x00\x0c":
                pos += 1
            elif b == ord("%"):
                nl = self.raw.find(b"\n", pos)
                cr = self.raw.find(b"\r", pos)
                if nl == -1 and cr == -1:
                    return n
                if nl == -1:
                    pos = cr + 1
                elif cr == -1:
                    pos = nl + 1
                else:
                    pos = min(nl, cr) + 1
            else:
                break
        return pos

    def _read_token_end(self, pos: int) -> int:
        n = len(self.raw)
        while pos < n:
            if self.raw[pos] in b" \t\r\n\x00\x0c()<>[]{}/%":
                break
            pos += 1
        return pos

    def _decode_name(self, raw_name: bytes) -> bytes:
        out = bytearray()
        i = 0
        while i < len(raw_name):
            if raw_name[i] == ord("#") and i + 2 < len(raw_name):
                try:
                    out.append(int(raw_name[i + 1 : i + 3], 16))
                    i += 3
                    continue
                except ValueError:
                    pass
            out.append(raw_name[i])
            i += 1
        return bytes(out)

    def _parse_literal_string(self, pos: int) -> tuple[bytes, int]:
        pos += 1  # skip '('
        depth = 1
        out = bytearray()
        n = len(self.raw)
        while pos < n and depth > 0:
            b = self.raw[pos]
            if b == ord("\\"):
                pos += 1
                if pos >= n:
                    break
                esc = self.raw[pos]
                mapping = {
                    ord("n"): b"\n",
                    ord("r"): b"\r",
                    ord("t"): b"\t",
                    ord("b"): b"\b",
                    ord("f"): b"\f",
                    ord("("): b"(",
                    ord(")"): b")",
                    ord("\\"): b"\\",
                }
                if esc in mapping:
                    out.extend(mapping[esc])
                    pos += 1
                elif esc in b"\r\n":
                    if esc == ord("\r") and pos + 1 < n and self.raw[pos + 1] == ord("\n"):
                        pos += 2
                    else:
                        pos += 1
                elif ord("0") <= esc <= ord("7"):
                    oct_digits = bytes([esc])
                    pos += 1
                    for _ in range(2):
                        if pos < n and ord("0") <= self.raw[pos] <= ord("7"):
                            oct_digits += bytes([self.raw[pos]])
                            pos += 1
                        else:
                            break
                    out.append(int(oct_digits, 8) & 0xFF)
                else:
                    out.append(esc)
                    pos += 1
            elif b == ord("("):
                depth += 1
                out.append(b)
                pos += 1
            elif b == ord(")"):
                depth -= 1
                if depth > 0:
                    out.append(b)
                pos += 1
            else:
                out.append(b)
                pos += 1
        return bytes(out), pos

    def _parse_hex_string(self, pos: int) -> tuple[bytes, int]:
        pos += 1  # skip '<'
        end = self.raw.find(b">", pos)
        if end == -1:
            end = len(self.raw)
        hex_bytes = re.sub(rb"\s+", b"", self.raw[pos:end])
        if len(hex_bytes) % 2 == 1:
            hex_bytes += b"0"
        try:
            decoded = bytes.fromhex(hex_bytes.decode("ascii"))
        except ValueError:
            decoded = b""
        return decoded, min(end + 1, len(self.raw))

    def parse_value(self, pos: int) -> tuple[Any, int]:
        pos = self._skip_ws_comments(pos)
        n = len(self.raw)
        if pos >= n:
            return None, pos
        b = self.raw[pos]
        if b == ord("<"):
            if pos + 1 < n and self.raw[pos + 1] == ord("<"):
                return self._parse_dict(pos)
            return self._parse_hex_string(pos)
        if b == ord("("):
            return self._parse_literal_string(pos)
        if b == ord("["):
            pos += 1
            items = []
            while True:
                pos = self._skip_ws_comments(pos)
                if pos >= n:
                    break
                if self.raw[pos] == ord("]"):
                    pos += 1
                    break
                val, pos = self.parse_value(pos)
                items.append(val)
            return items, pos
        if b == ord("/"):
            end = self._read_token_end(pos + 1)
            return Name(self._decode_name(self.raw[pos + 1 : end])), end

        end = self._read_token_end(pos)
        tok = self.raw[pos:end]
        if tok == b"true":
            return True, end
        if tok == b"false":
            return False, end
        if tok == b"null":
            return None, end

        # Check for indirect reference: INT INT R
        if re.fullmatch(rb"\d+", tok):
            saved = end
            p2 = self._skip_ws_comments(end)
            end2 = self._read_token_end(p2)
            tok2 = self.raw[p2:end2]
            if re.fullmatch(rb"\d+", tok2):
                p3 = self._skip_ws_comments(end2)
                end3 = self._read_token_end(p3)
                if self.raw[p3:end3] == b"R":
                    return Ref(int(tok), int(tok2)), end3
            return int(tok), saved

        if re.fullmatch(rb"[+-]?\d+", tok):
            return int(tok), end
        try:
            return float(tok), end
        except ValueError:
            return tok.decode("latin1", errors="replace"), end

    def _parse_dict(self, pos: int) -> tuple[dict[str, Any], int]:
        pos += 2  # skip '<<'
        d: dict[str, Any] = {}
        n = len(self.raw)
        while True:
            pos = self._skip_ws_comments(pos)
            if pos >= n:
                break
            if self.raw[pos : pos + 2] == b">>":
                pos += 2
                break
            key_val, pos = self.parse_value(pos)
            if not isinstance(key_val, Name):
                break
            val, pos = self.parse_value(pos)
            d[key_val.text()] = val
        return d, pos

    def _parse_indirect_at(self, offset: int) -> Any:
        pos = self._skip_ws_comments(offset)
        m = re.match(rb"(\d+)\s+(\d+)\s+obj\b", self.raw[pos : pos + 40])
        if not m:
            return None
        pos += m.end()
        val, pos = self.parse_value(pos)
        pos = self._skip_ws_comments(pos)
        if isinstance(val, dict) and self.raw[pos : pos + 6] == b"stream":
            pos += 6
            if self.raw[pos : pos + 2] == b"\r\n":
                pos += 2
            elif self.raw[pos : pos + 1] in (b"\r", b"\n"):
                pos += 1
            length = val.get("Length")
            if isinstance(length, Ref):
                length = self.resolve(length)
            if isinstance(length, int) and length >= 0:
                stream_bytes = self.raw[pos : pos + length]
            else:
                end_idx = self.raw.find(b"endstream", pos)
                if end_idx == -1:
                    stream_bytes = b""
                else:
                    stream_bytes = self.raw[pos:end_idx].rstrip(b"\r\n")
            return StreamObj(val, stream_bytes)
        return val

    def _load_xref(self) -> None:
        tail = self.raw[-2048:] if len(self.raw) > 2048 else self.raw
        matches = list(re.finditer(rb"startxref\s+(\d+)\s+%%EOF", tail))
        if matches:
            startxref = int(matches[-1].group(1))
        else:
            m = re.search(rb"startxref\s+(\d+)", tail)
            if not m:
                self._scan_objects_fallback()
                return
            startxref = int(m.group(1))

        visited: set[int] = set()
        self._read_xref_at(startxref, visited)
        if not self.xref:
            self._scan_objects_fallback()

    def _read_xref_at(self, offset: int, visited: set[int]) -> None:
        if offset in visited or offset < 0 or offset >= len(self.raw):
            return
        visited.add(offset)
        pos = self._skip_ws_comments(offset)
        if self.raw[pos : pos + 4] == b"xref":
            self._read_classic_xref(pos, visited)
        else:
            obj = self._parse_indirect_at(pos)
            if isinstance(obj, StreamObj) and isinstance(obj.dict.get("Type"), Name):
                if obj.dict["Type"].text() == "XRef":
                    self._read_xref_stream(obj, visited)

    def _read_classic_xref(self, pos: int, visited: set[int]) -> None:
        pos += 4
        n = len(self.raw)
        while pos < n:
            pos = self._skip_ws_comments(pos)
            if self.raw[pos : pos + 7] == b"trailer":
                pos += 7
                trailer_dict, _ = self.parse_value(pos)
                if isinstance(trailer_dict, dict):
                    for k, v in trailer_dict.items():
                        self.trailer.setdefault(k, v)
                    prev = trailer_dict.get("Prev")
                    if isinstance(prev, int):
                        self._read_xref_at(prev, visited)
                    xref_stm = trailer_dict.get("XRefStm")
                    if isinstance(xref_stm, int):
                        self._read_xref_at(xref_stm, visited)
                break
            m = re.match(rb"(\d+)\s+(\d+)\b", self.raw[pos : pos + 40])
            if not m:
                break
            first_num = int(m.group(1))
            count = int(m.group(2))
            pos += m.end()
            for i in range(count):
                pos = self._skip_ws_comments(pos)
                entry = self.raw[pos : pos + 20]
                em = re.match(rb"(\d{10})\s+(\d{5})\s+([nf])", entry)
                if not em:
                    break
                off = int(em.group(1))
                gen = int(em.group(2))
                kind = em.group(3).decode("ascii")
                obj_num = first_num + i
                if kind == "n" and obj_num not in self.xref:
                    self.xref[obj_num] = ("n", off, gen)
                pos += len(em.group(0))

    def _read_xref_stream(self, stm: StreamObj, visited: set[int]) -> None:
        d = stm.dict
        for k, v in d.items():
            self.trailer.setdefault(k, v)
        w = d.get("W")
        if not isinstance(w, list) or len(w) != 3:
            return
        w0, w1, w2 = int(w[0]), int(w[1]), int(w[2])
        entry_len = w0 + w1 + w2
        size = int(d.get("Size", 0) or 0)
        index = d.get("Index")
        if isinstance(index, list) and len(index) >= 2:
            ranges = [
                (int(index[i]), int(index[i + 1])) for i in range(0, len(index) - 1, 2)
            ]
        else:
            ranges = [(0, size)]

        raw = stm.data()
        cursor = 0
        for start, count in ranges:
            for i in range(count):
                if cursor + entry_len > len(raw):
                    return
                rec = raw[cursor : cursor + entry_len]
                cursor += entry_len
                f0 = int.from_bytes(rec[0:w0], "big") if w0 else 1
                f1 = int.from_bytes(rec[w0 : w0 + w1], "big") if w1 else 0
                f2 = int.from_bytes(rec[w0 + w1 : entry_len], "big") if w2 else 0
                obj_num = start + i
                if obj_num in self.xref:
                    continue
                if f0 == 1:
                    self.xref[obj_num] = ("n", f1, f2)
                elif f0 == 2:
                    self.xref[obj_num] = ("c", f1, f2)

        prev = d.get("Prev")
        if isinstance(prev, int):
            self._read_xref_at(prev, visited)

    def _scan_objects_fallback(self) -> None:
        for m in re.finditer(rb"(?m)^(\d+)\s+(\d+)\s+obj\b", self.raw):
            obj_num = int(m.group(1))
            gen = int(m.group(2))
            self.xref.setdefault(obj_num, ("n", m.start(), gen))
        t_matches = list(re.finditer(rb"trailer\s*<<", self.raw))
        if t_matches:
            td, _ = self.parse_value(t_matches[-1].end() - 2)
            if isinstance(td, dict):
                self.trailer = td

    def _read_from_objstm(self, stm_num: int, target_obj_num: int) -> Any:
        if stm_num not in self._objstm_cache:
            stm = self.get_object(stm_num)
            if not isinstance(stm, StreamObj):
                self._objstm_cache[stm_num] = {}
                return None
            n_objs = int(stm.dict.get("N", 0) or 0)
            first = int(stm.dict.get("First", 0) or 0)
            data = stm.data()
            header = data[:first].decode("latin1", errors="replace").split()
            pairs: list[tuple[int, int]] = []
            for i in range(0, min(len(header) - 1, n_objs * 2), 2):
                pairs.append((int(header[i]), int(header[i + 1])))
            sub_parser = PdfParser.__new__(PdfParser)
            sub_parser.raw = data[first:]
            sub_parser.objects = {}
            sub_parser.xref = {}
            sub_parser.trailer = {}
            sub_parser._objstm_cache = {}
            parsed_map: dict[int, Any] = {}
            for obj_id, rel_off in pairs:
                val, _ = sub_parser.parse_value(rel_off)
                parsed_map[obj_id] = val
            self._objstm_cache[stm_num] = parsed_map
        return self._objstm_cache[stm_num].get(target_obj_num)

    def get_object(self, num: int) -> Any:
        if num in self.objects:
            return self.objects[num]
        loc = self.xref.get(num)
        if not loc:
            return None
        kind, a, _b = loc
        if kind == "n":
            val = self._parse_indirect_at(a)
        elif kind == "c":
            val = self._read_from_objstm(a, num)
        else:
            val = None
        self.objects[num] = val
        return val

    def resolve(self, val: Any) -> Any:
        seen: set[int] = set()
        while isinstance(val, Ref):
            if val.num in seen:
                return None
            seen.add(val.num)
            val = self.get_object(val.num)
        return val


def collect_pages(
    parser: PdfParser, node_ref: Any, inherited_resources: dict[str, Any] | None = None
) -> list[tuple[dict[str, Any], dict[str, Any]]]:
    node = parser.resolve(node_ref)
    if not isinstance(node, dict):
        return []
    res = parser.resolve(node.get("Resources"))
    merged_res: dict[str, Any] = {}
    if isinstance(inherited_resources, dict):
        merged_res.update(inherited_resources)
    if isinstance(res, dict):
        merged_res.update(res)

    node_type = node.get("Type")
    if isinstance(node_type, Name) and node_type.text() == "Pages":
        kids = parser.resolve(node.get("Kids"))
        pages: list[tuple[dict[str, Any], dict[str, Any]]] = []
        if isinstance(kids, list):
            for kid in kids:
                pages.extend(collect_pages(parser, kid, merged_res))
        return pages

    if isinstance(node_type, Name) and node_type.text() == "Page":
        return [(node, merged_res)]

    return []


def inspect_font(parser: PdfParser, res_name: str, font_ref: Any) -> dict[str, Any]:
    font_dict = parser.resolve(font_ref)
    if not isinstance(font_dict, dict):
        return {
            "resource": res_name,
            "base_font": "<invalid>",
            "subtype": "<unknown>",
            "encoding": None,
            "embedded": False,
            "subset": False,
            "subset_prefix": None,
            "to_unicode": False,
        }

    subtype_obj = parser.resolve(font_dict.get("Subtype"))
    subtype = subtype_obj.text() if isinstance(subtype_obj, Name) else "<unknown>"

    base_obj = parser.resolve(font_dict.get("BaseFont"))
    base_bytes = base_obj.value if isinstance(base_obj, Name) else b"<none>"
    base_font = base_bytes.decode("latin1", errors="replace")

    enc_obj = parser.resolve(font_dict.get("Encoding"))
    if isinstance(enc_obj, Name):
        encoding: str | None = enc_obj.text()
    elif isinstance(enc_obj, dict):
        be = parser.resolve(enc_obj.get("BaseEncoding"))
        encoding = be.text() if isinstance(be, Name) else "CustomDict"
    else:
        encoding = None

    descriptor = parser.resolve(font_dict.get("FontDescriptor"))
    descendant_subtype: str | None = None
    if subtype == "Type0":
        desc_arr = parser.resolve(font_dict.get("DescendantFonts"))
        if isinstance(desc_arr, list) and desc_arr:
            desc_font = parser.resolve(desc_arr[0])
            if isinstance(desc_font, dict):
                ds = parser.resolve(desc_font.get("Subtype"))
                if isinstance(ds, Name):
                    descendant_subtype = ds.text()
                if base_font == "<none>":
                    db = parser.resolve(desc_font.get("BaseFont"))
                    if isinstance(db, Name):
                        base_bytes = db.value
                        base_font = base_bytes.decode("latin1", errors="replace")
                if not isinstance(descriptor, dict):
                    descriptor = parser.resolve(desc_font.get("FontDescriptor"))

    embedded = False
    if isinstance(descriptor, dict):
        for key in ("FontFile", "FontFile2", "FontFile3"):
            if parser.resolve(descriptor.get(key)) is not None:
                embedded = True
                break

    m = SUBSET_RE.match(base_bytes)
    subset = m is not None
    subset_prefix = m.group(1).decode("ascii") if m else None
    to_unicode = parser.resolve(font_dict.get("ToUnicode")) is not None

    full_subtype = f"{subtype}/{descendant_subtype}" if descendant_subtype else subtype

    return {
        "resource": res_name,
        "base_font": base_font,
        "subtype": full_subtype,
        "encoding": encoding,
        "embedded": embedded,
        "subset": subset,
        "subset_prefix": subset_prefix,
        "to_unicode": to_unicode,
    }


def inspect_pdf(path: Path) -> dict[str, Any]:
    raw = path.read_bytes()
    parser = PdfParser(raw)
    root = parser.resolve(parser.trailer.get("Root"))
    if not isinstance(root, dict):
        raise ValueError(f"{path}: could not locate PDF /Root catalog")

    pages_raw = collect_pages(parser, root.get("Pages"))
    pages_out: list[dict[str, Any]] = []
    for idx, (page_dict, resources) in enumerate(pages_raw, start=1):
        rotate = int(parser.resolve(page_dict.get("Rotate")) or 0)
        font_map = parser.resolve(resources.get("Font"))
        fonts: list[dict[str, Any]] = []
        if isinstance(font_map, dict):
            for res_name in sorted(font_map.keys()):
                fonts.append(inspect_font(parser, res_name, font_map[res_name]))
        pages_out.append({"page": idx, "rotate": rotate, "fonts": fonts})

    return {"file": str(path), "pages": pages_out}


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description="List PDF font resources per page.")
    ap.add_argument("pdfs", nargs="+", type=Path, help="PDF file(s) to inspect")
    ap.add_argument("--json", action="store_true", help="Emit JSON output")
    args = ap.parse_args(argv)

    reports = [inspect_pdf(p) for p in args.pdfs]
    if args.json:
        print(json.dumps(reports, indent=2))
        return 0

    for idx, rep in enumerate(reports):
        if idx > 0:
            print()
        print(f"=== {rep['file']} ===")
        for page in rep["pages"]:
            rot = f" (Rotate {page['rotate']})" if page["rotate"] else ""
            print(f"Page {page['page']}{rot}:")
            if not page["fonts"]:
                print("  (no fonts)")
                continue
            for f in page["fonts"]:
                enc = f["encoding"] or "-"
                print(
                    f"  /{f['resource']:<6} BaseFont={f['base_font']:<32} "
                    f"Subtype={f['subtype']:<20} Encoding={enc:<14} "
                    f"embedded={str(f['embedded']):<5} subset={str(f['subset']):<5} "
                    f"ToUnicode={f['to_unicode']}"
                )
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
