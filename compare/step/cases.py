#!/usr/bin/env python3
"""Acceptance cases for reading STEP files, written out as Blood and Rust tests.

    python3 compare/step/cases.py           # writes both test files
    python3 compare/step/cases.py --check   # also compares the values with IfcOpenShell

The expected answers come from `read` below, a third reader written from SPEC.md. `--check` holds
its values against IfcOpenShell on two whole IFC files: one that IfcOpenShell wrote itself, and one
with every kind of value and text. IfcOpenShell doesn't say where an error is, so the error cases
rest on SPEC.md alone.
"""
import decimal
import math
import re
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
BLOOD_TESTS = ROOT / "packages/plasma/step_acceptance_tests.blood"
RUST_TESTS = HERE / "rust/tests/acceptance.rs"

KINDS = ["UnexpectedEnd", "UnexpectedCharacter", "InvalidNumber", "InvalidText", "DuplicateId", "TooDeep"]


# ---------------------------------------------------------------------------- the reader in Python


class Wrong(Exception):
    def __init__(self, kind, at, either=False):
        super().__init__(f"{kind} at {at}")
        self.kind, self.at = kind, at
        # Whether SPEC.md allows another answer: something wrong inside a text that never closes.
        self.either = either


NAME = re.compile(rb"[A-Z_][A-Z0-9_]*")
HEX = {2: re.compile(rb"[0-9A-F]{2}"), 4: re.compile(rb"[0-9A-F]{4}"), 8: re.compile(rb"[0-9A-F]{8}")}


class Read:
    """Values are tuples: ("null",), ("ref", 12), ("list", [...]), ("typed", name, value), ..."""

    def __init__(self, data):
        self.data, self.at = data, 0
        self.header, self.entities, self.ids = [], [], set()
        self.word(b"ISO-10303-21"), self.sign(b";"), self.word(b"HEADER"), self.sign(b";")
        while (name := self.name()) != "ENDSEC":
            self.header.append((name, self.list(1)))
            self.sign(b";")
        self.sign(b";")
        while True:
            self.word(b"DATA"), self.sign(b";")
            while self.next() == b"#":
                self.entities.append(self.entity())
            self.word(b"ENDSEC"), self.sign(b";")
            if self.next() != b"D":
                break
        self.word(b"END-ISO-10303-21"), self.sign(b";")
        self.blanks()
        if self.at < len(data):
            self.unexpected()

    def unexpected(self):
        raise Wrong("UnexpectedCharacter", self.at)

    def byte(self):
        if self.at >= len(self.data):
            raise Wrong("UnexpectedEnd", len(self.data))
        return self.data[self.at : self.at + 1]

    def blanks(self):
        while self.at < len(self.data):
            two = self.data[self.at : self.at + 2]
            if two[:1] in b" \t\r\n":
                self.at += 1
            elif two == b"/*":
                end = self.data.find(b"*/", self.at + 2)
                self.at = len(self.data) if end < 0 else end + 2
                if end < 0:
                    self.byte()
            elif two == b"/":
                self.at += 1
                self.byte()
            else:
                return

    def next(self):
        self.blanks()
        return self.byte()

    def sign(self, wanted):
        if self.next() != wanted:
            self.unexpected()
        self.at += 1

    def word(self, wanted):
        self.blanks()
        for b in wanted:
            if self.byte()[0] != b:
                self.unexpected()
            self.at += 1

    def match(self, pattern):
        found = pattern.match(self.data, self.at)
        if not found:
            self.byte()
            self.unexpected()
        self.at = found.end()
        self.byte()
        return found.group().decode()

    def name(self):
        if self.next() == b"!":
            self.at += 1
            return "!" + self.match(NAME)
        return self.match(NAME)

    def id(self):
        start = self.at
        self.at += 1
        number = int(self.match(re.compile(rb"[0-9]+")))
        if number >= 2**64:
            raise Wrong("InvalidNumber", start)
        return number

    def entity(self):
        start = self.at
        number = self.id()
        if number in self.ids:
            raise Wrong("DuplicateId", start)
        self.ids.add(number)
        self.sign(b"=")
        records = []
        if self.next() == b"(":
            self.at += 1
            while True:
                records.append((self.name(), self.list(1)))
                if self.next() == b")":
                    break
            self.at += 1
        else:
            records.append((self.name(), self.list(1)))
        self.sign(b";")
        return number, records

    def open(self, depth):
        if self.next() != b"(":
            self.unexpected()
        if depth > 64:
            raise Wrong("TooDeep", self.at)
        self.at += 1

    def list(self, depth):
        self.open(depth)
        values = []
        if self.next() == b")":
            self.at += 1
            return values
        while True:
            values.append(self.value(depth))
            if self.next() == b")":
                self.at += 1
                return values
            self.sign(b",")

    def value(self, depth):
        b = self.next()
        if b == b"$" or b == b"*":
            self.at += 1
            return ("null",) if b == b"$" else ("derived",)
        if b == b"#":
            return ("ref", self.id())
        if b in b"+-0123456789":
            return self.number()
        if b == b"'":
            return ("text", self.text())
        if b == b"(":
            return ("list", self.list(depth + 1))
        if b == b".":
            self.at += 1
            name = self.match(NAME)
            if self.byte() != b".":
                self.unexpected()
            self.at += 1
            return ("enum", name)
        if b == b'"':
            self.at += 1
            digits = self.match(re.compile(rb"[0-3][0-9A-F]*"))
            if self.byte() != b'"':
                self.unexpected()
            self.at += 1
            return ("binary", digits)
        name = self.name()
        self.open(depth + 1)
        value = self.value(depth + 1)
        self.sign(b")")
        return ("typed", name, value)

    def number(self):
        start = self.at
        if self.byte() in b"+-":
            self.at += 1
        self.match(re.compile(rb"[0-9]+"))
        if self.byte() != b".":
            number = int(self.data[start : self.at])
            if not -(2**63) <= number < 2**63:
                raise Wrong("InvalidNumber", start)
            return ("integer", number)
        self.at += 1
        self.match(re.compile(rb"[0-9]*"))
        if self.byte() == b"E":
            self.at += 1
            if self.byte() in b"+-":
                self.at += 1
            self.match(re.compile(rb"[0-9]+"))
        number = nearest(self.data[start : self.at].decode())
        if number in (float("inf"), float("-inf")):
            raise Wrong("InvalidNumber", start)
        return ("real", number)

    def text(self):
        try:
            return self.open_text()
        except Wrong as wrong:
            if wrong.kind == "InvalidText":
                # Is there a closing quote after what is wrong?
                rest = re.sub(rb"\\S\\.|''", b"", self.data[wrong.at + 1 :], flags=re.S)
                wrong.either = b"'" not in rest
            raise

    def open_text(self):
        self.at += 1
        out = []
        while True:
            b = self.byte()
            if b == b"'":
                self.at += 1
                if self.byte() != b"'":
                    return "".join(out)
                out.append("'")
                self.at += 1
            elif b == b"\\":
                out.append(self.escape())
            elif b in b"\r\n":
                self.at += 1
            elif b < b" ":
                raise Wrong("InvalidText", self.at)
            else:
                for size in (1, 2, 3, 4):
                    try:
                        out.append(self.data[self.at : self.at + size].decode())
                        break
                    except UnicodeDecodeError:
                        pass
                else:
                    raise Wrong("InvalidText", self.at)
                self.at += size

    def escape(self):
        invalid = Wrong("InvalidText", self.at)
        rest = self.data[self.at :]
        if rest.startswith(b"\\\\"):
            self.at += 2
            return "\\"
        if found := re.match(rb"\\S\\([ -~])", rest):
            self.at += 4
            return chr(found[1][0] + 128)
        if rest.startswith(b"\\PA\\"):
            self.at += 4
            return ""
        if found := re.match(rb"\\X\\([0-9A-F]{2})", rest):
            self.at += 5
            return chr(int(found[1], 16))
        found = re.match(rb"\\X2\\((?:[0-9A-F]{4})+)\\X0\\", rest)
        codec = "utf-16-be"
        if not found:
            found = re.match(rb"\\X4\\((?:[0-9A-F]{8})+)\\X0\\", rest)
            codec = "utf-32-be"
        if not found:
            raise invalid
        self.at += found.end()
        try:
            return bytes.fromhex(found[1].decode()).decode(codec)
        except UnicodeDecodeError:
            raise invalid


def nearest(text):
    """The closest float. Through Decimal, whose exponent isn't cut short."""
    digits, _, exponent = text.partition("E")
    if not digits.strip("+-.0"):
        return float(digits)
    if abs(int(exponent or 0)) > 10**7:
        return math.copysign(math.inf if int(exponent) > 0 else 0.0, float(digits[0] + "1") if digits[0] in "+-" else 1.0)
    return float(decimal.Decimal(digits).scaleb(int(exponent or 0), CONTEXT))


CONTEXT = decimal.Context(prec=2000000, Emin=-(10**9), Emax=10**9)


def missing_refs(file):
    found = set()

    def visit(value):
        if value[0] == "ref":
            found.add(value[1])
        elif value[0] == "list":
            for v in value[1]:
                visit(v)
        elif value[0] == "typed":
            visit(value[2])

    for _, records in file.entities:
        for _, values in records:
            visit(("list", values))
    return sorted(found - file.ids)


# ------------------------------------------------------------------ answers as one line of plain text


def show(value):
    kind = value[0]
    if kind == "null":
        return "$"
    if kind == "derived":
        return "*"
    if kind == "ref":
        return f"#{value[1]}"
    if kind == "integer":
        return f"i{value[1]}"
    if kind == "real":
        return f"r{struct.unpack('>Q', struct.pack('>d', value[1]))[0]:016x}"
    if kind == "text":
        return "'" + "".join(c if " " <= c <= "~" and c not in "'\"" else f"{{{ord(c)}}}" for c in value[1]) + "'"
    if kind == "enum":
        return f".{value[1]}."
    if kind == "binary":
        return f"b{value[1]}"
    if kind == "list":
        return "(" + ",".join(map(show, value[1])) + ")"
    return f"{value[1]}({show(value[2])})"


def show_record(record):
    return record[0] + show(("list", record[1]))


def show_file(file):
    lines = [show_record(r) for r in file.header]
    lines += [f"#{number}=" + "&".join(map(show_record, records)) for number, records in file.entities]
    return ";".join(lines)


# ---------------------------------------------------------------------------------------- the cases

SMALL = rb"""ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');
FILE_NAME('house.ifc','2026-12-26T09:00:00',(''),(''),'','','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCCARTESIANPOINT((0.,2.5,-1.E-3));
/* a comment */
#7=IFCWALL('2O2Fr$t4X7Zf8NOew3FNr2',#2,'Au\X2\00DF\X0\enwand',$,$,#1,*,.STANDARD.);
#12=IFCPROPERTYSINGLEVALUE('Breite',$,IFCLABEL('5\X\B2 \S\d'),$);
#5=(NAMED_UNIT(*)SI_UNIT($,.METRE.));
ENDSEC;
END-ISO-10303-21;
"""


def record(values, name=b"A"):
    return b"ISO-10303-21;HEADER;ENDSEC;DATA;#1=" + name + b"(" + values + b");ENDSEC;END-ISO-10303-21;"


def data(records):
    return b"ISO-10303-21;HEADER;ENDSEC;DATA;" + records + b"ENDSEC;END-ISO-10303-21;"


def nested(lists, inner=b""):
    return record(b"(" * lists + inner + b")" * lists)


TAIL = b"ENDSEC;END-ISO-10303-21;"

READS = {
    "the example in the spec": [SMALL],
    "a file with nothing in it": [data(b"")],
    "blanks of every kind between any two tokens": [
        b"\t/**/ISO-10303-21 ; /* * / ** */\r\nHEADER\n;A ( ) ;ENDSEC ;DATA/*;*/;#1 = A /*'*/ ( $ , * ) ; ENDSEC ; END-ISO-10303-21 ; \n/***/",
        data(b"#1 = ( A ( ) B ( ( ) , C ( 1 ) ) ) ;"),
        b"/*\xff\xfe\x00*/" + data(b"#1=A();"),
    ],
    "several data sections": [
        b"ISO-10303-21;HEADER;ENDSEC;DATA;#3=A();ENDSEC;DATA;ENDSEC;DATA;#2=B(#3);" + TAIL,
    ],
    "header records keep their order and names": [
        b"ISO-10303-21;HEADER;B(1);A((2),'x');B();ENDSECX(3);ENDSE();!OWN(4);ENDSEC;DATA;" + TAIL,
    ],
    "integers up to both limits": [
        record(b"0,-0,+3,-12,007,9223372036854775807,-9223372036854775808,+9223372036854775807,00000000000000000000000012"),
    ],
    "reals round to the closest number": [
        record(b"1.,-0.5,+2.25,1.5E-3,1.E3,1.E+3,0.1,0.30000000000000004,00012.50,-0."),
        record(b"3.14159265358979323846264338327950288,9007199254740993.,9007199254740992.99999999,123456789012345678901234567890."),
        record(b"1.7976931348623157E308,4.9E-324,2.4703282292062327E-324,2.4703282292062328E-324,1.E-400,2.2250738585072011E-308,-1.E-9999999999,0.E99999999999"),
    ],
    "reals with a million digits": [
        record(b"0." + b"0" * 1000000 + b"25E1000001"),
        record(b"-25" + b"0" * 1000000 + b".E-1000001"),
        record(b"0." + b"0" * 100000 + b"1"),
        record(b"-0." + b"0" * 2000 + b"E99999999999999999999999999999999999999999"),
        record(b"0." + b"0" * 2000 + b"1E-99999999999999999999999999999999999999999"),
        record(b"9007199254740993." + b"0" * 5000 + b"1"),
    ],
    "record numbers up to the limit": [
        data(b"#18446744073709551615=A(#18446744073709551615,#0,#007);#0=B();#007=C();"),
    ],
    "enums and binaries": [record(b".T.,.F.,.STANDARD.,._A9_.,.ENDSEC.,\"0\",\"3FF\",\"0123456789ABCDEF\"")],
    "typed values": [
        record(b"IFCLABEL('x'),!OWN($),A(B(C(1))),A((1,2)),(IFCREAL(1.),IFCREAL(2.)),A(#3)"),
    ],
    "nested lists, empty ones too": [record(b"(),(()),((),()),((1,(2.)),('a'))"), record(b"")],
    "several records in one entity": [
        data(b"#5=(NAMED_UNIT(*)SI_UNIT($,.METRE.));#6=(A());#7=A();#8=(A()A()A(1));"),
    ],
    "names with digits, underscores and a leading !": [
        data(b"#1=_();#2=A_1_B2();#3=!OWN_9(!OWN(1));#4=ENDSEC();#5=DATA();"),
    ],
    "text stands for itself": [
        record(b"'','a','a b;c,(d)#1=/*e*/ $ * \"',' ~'"),
        record("'Außenwand','壁と床','🏠','a\u007f\u0080\u00a0'".encode()),
        record(b"'one\r\ntwo\nthree\r','\n'"),
    ],
    "doubled quotes and backslashes in text": [
        record(rb"'''','''''','it''s','a''','''a','\\','\\\\','\\X\\E4','\\''','C:\\new'"),
    ],
    r"text with \X\, \S\ and \PA\ ": [
        record(rb"'\X\E4','\X\00\X\7F\X\FF','5\X\B2','\X\27','\X\5C\X\5C'"),
        record(rb"'\S\d','\S\ ','\S\~','\S\'','\S\'''','\S\\','\S\\\\','\PA\\S\D\PA\','a\PA\b'"),
    ],
    r"text with \X2\ and \X4\ ": [
        record(rb"'\X2\58C1\X0\','Au\X2\00DF\X0\en','\X2\58C15E8A\X0\\X2\0041\X0\'"),
        record(rb"'\X2\D83CDFE0\X0\','\X2\0041D83CDFE00042\X0\','\X2\DBFFDFFF\X0\','\X2\D800DC00\X0\','\X2\0000FFFFD7FFE000\X0\'"),
        record(rb"'\X4\0001F3E0\X0\','\X4\0001F3E000000041\X0\','\X4\0010FFFF\X0\','\X4\0000D7FF0000E000\X0\'"),
    ],
    "nesting up to the limit": [nested(63), nested(62, b"A(1)"), record(b"A(" * 63 + b"$" + b")" * 63)],
    "a comment ends at the first */": [
        data(b"/* /* */#1=A();/***//**/#2=B(/*)*/);/*/*/"),
    ],
}

ERRORS = {
    "the fixed words must be there": [
        b"",
        b"  ",
        b"ISO-10303-22;HEADER;ENDSEC;DATA;" + TAIL,
        b"iso-10303-21;",
        b"ISO -10303-21;",
        b"ISO-10303-21 HEADER;",
        b"ISO-10303-21;DATA;" + TAIL,
        b"ISO-10303-21;HEADER;DATA;" + TAIL,
        b"ISO-10303-21;HEADER;ENDSEC;" + TAIL,
        b"ISO-10303-21;HEADER;ENDSEC;END-ISO-10303-21;",
        b"ISO-10303-21;HEADER;ENDSEC();ENDSEC;DATA;" + TAIL,
        b"ISO-10303-21;HEADER;#1=A();ENDSEC;DATA;" + TAIL,
        b"\xef\xbb\xbf" + data(b""),
    ],
    "data sections and the end": [
        data(b"A();"),
        data(b"#1=A();EMDSEC;"),
        b"ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;DATX;" + TAIL,
        b"ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;#1=A();",
        b"ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;ENDSEC;",
        data(b"") + b" x",
        data(b"") + data(b""),
        data(b"") + b"\x00",
    ],
    "a comment that never ends, or a lone slash": [
        data(b"/* #1=A();"),
        data(b"") + b"/*/",
        data(b"") + b"/*",
        data(b"") + b"/",
        data(b"/ #1=A();"),
        data(b"//"),
    ],
    "records with something missing": [
        data(b"#1;"),
        data(b"#1=;"),
        data(b"#1=A;"),
        data(b"#1=A()"),
        data(b"#=A();"),
        data(b"# 1=A();"),
        data(b"#1=();"),
        data(b"#1=(A();"),
        data(b"#1=(A(),B());"),
        data(b"#1=((A()));"),
        data(b"#1=(A()B);"),
        data(b"#1=a();"),
        data(b"#1=A b();"),
        data(b"#1=1A();"),
        data(b"#1=! A();"),
        data(b"#1=!!A();"),
        data(b"#-1=A();"),
        data(b"#1x=A();"),
        data(b"#1=\xc3\x84();"),
    ],
    "lists and typed values with something missing": [
        record(b","),
        record(b"1,"),
        record(b",1"),
        record(b"1 2"),
        record(b"(1"),
        record(b"1)"),
        record(b"A"),
        record(b"A()"),
        record(b"A(1,2)"),
        record(b"A 1"),
        record(b"a"),
        record(b"-"),
        record(b"&"),
        record(b"''''''''"[:7] + b"a"),
        record(b"'a' 'b'"),
    ],
    "numbers written wrong": [
        record(b"+"),
        record(b"- 1"),
        record(b"--1"),
        record(b".5"),
        record(b"-.5"),
        record(b"1.5E"),
        record(b"1.5E+"),
        record(b"1.5X"),
        record(b"1.5e3"),
        record(b"1E5"),
        record(b"1.5.2"),
        record(b"1.5E3.0"),
        record(b"1.5E 3"),
        record(b"0x10"),
        record(b"1_000"),
        record(b"#"),
        record(b"#A"),
        record(b"#+1"),
        record(b"# 1"),
    ],
    "numbers that are too large": [
        record(b"9223372036854775808"),
        record(b"1,-9223372036854775809"),
        record(b"+9223372036854775808"),
        record(b"99999999999999999999999999"),
        record(b"18446744073709551616"),
        record(b"99999999999999999999X"),
        record(b"1.8E308"),
        record(b"1,-1.E309"),
        record(b"1.7976931348623159E308"),
        record(b"1.E99999999999999999999"),
        record(b"9" * 400 + b"."),
        record(b"1" + b"0" * 2000 + b".E1000000"),
        record(b"1" + b"0" * 2000 + b".E99999999999999999999999999999999999999999"),
        record(b"#18446744073709551616"),
        record(b"#99999999999999999999999"),
        data(b"#18446744073709551616=A();"),
    ],
    "enums and binaries written wrong": [
        record(b".."),
        record(b".T"),
        record(b". T."),
        record(b".T ."),
        record(b".t."),
        record(b".1."),
        record(b".!T."),
        record(b".A-B."),
        record(b'""'),
        record(b'"4"'),
        record(b'"0a"'),
        record(b'"0G"'),
        record(b'"0'),
        record(b'" 0"'),
    ],
    "text with a wrong form": [
        record(rb"'a\b'"),
        record(rb"'\n'"),
        record(rb"'\'"),
        record(rb"'ab\X\4'"),
        record(rb"'\X\e4'"),
        record(rb"'\X\4G'"),
        record(rb"'\x\E4'"),
        record(rb"'\X3\0041\X0\'"),
        record(rb"'\S'"),
        record(b"'\\S\\\xc3\xa4'"),
        record(b"'\\S\\\n'"),
        record(b"'\\S\\\x7f'"),
        record(rb"'\PB\'"),
        record(rb"'\PA'"),
        record(rb"'\P\'"),
    ],
    r"text with a wrong \X2\ or \X4\ ": [
        record(rb"'\X2\\X0\'"),
        record(rb"'\X2\004\X0\'"),
        record(rb"'\X2\00e4\X0\'"),
        record(rb"'\X2\0041'"),
        record(rb"'\X2\0041\X2\'"),
        record(rb"'\X2\0041\X0'"),
        record(b"'\\X2\\0041\n0042\\X0\\'"),
        record(rb"'xy\X2\D83C\X0\'"),
        record(rb"'\X2\D83C0041\X0\'"),
        record(rb"'\X2\D83CD83C\X0\'"),
        record(rb"'\X2\D83CE000\X0\'"),
        record(rb"'\X2\0041DFE0\X0\'"),
        record(rb"'\X2\D83C\X0\\X2\DFE0\X0\'"),
        record(rb"'\X4\\X0\'"),
        record(rb"'\X4\1F3E0\X0\'"),
        record(rb"'\X4\00110000\X0\'"),
        record(rb"'\X4\0000D83C0000DFE0\X0\'"),
        record(rb"'\X4\FFFFFFFF\X0\'"),
    ],
    "text with bytes that can't be there": [
        record(b"'a\tb'"),
        record(b"'\x00'"),
        record(b"'ab\x1f'"),
        record(b"'ab\xff'"),
        record(b"'\xe4'"),
        record(b"'a\xc3'"),
        record(b"'\xc3\xa4\x80'"),
        record(b"'\xc0\xaf'"),
        record(b"'\xe0\x80\xaf'"),
        record(b"'\xed\xa0\xbc'"),
        record(b"'\xf4\x90\x80\x80'"),
        record(b"'\xf0\x9f\x8f'"),
    ],
    "record numbers that were already used": [
        data(b"#1=A();#2=A();#1=A();"),
        data(b"#1=A();#01=A();"),
        data(b"#1=A();#1"),
        data(b"#1=A(); #1 x"),
        b"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A();ENDSEC;DATA;#1=A();" + TAIL,
    ],
    "nesting past the limit": [
        nested(64),
        nested(5000),
        record(b"(" * 100000),
        record(b"A(" * 64 + b"$" + b")" * 64),
        record(b"A(" * 50000),
        data(b"#1=(" + b"A(" + b"(" * 64 + b")" * 64 + b"));"),
    ],
}

# Read these files, then ask.
QUERIES = data(
    b"#40=WALL(#3,(#99,(#7,#98)));#3=POINT(1.);#50=(WALL(#40)DOOR(LINK(#97)));#7=DOOR(#99,#5,#7);"
    b"#2=WALLS();#8=(DOOR()DOOR());#0=!WALL(#1);"
)

# Bytes put in the place of every byte of SMALL.
SWAPS = b"';(),#A1./*\\ \"$\xc3"


def swapped():
    for at in range(len(SMALL)):
        for b in SWAPS:
            yield at, b, SMALL[:at] + bytes([b]) + SMALL[at + 1 :]


def answer(data):
    try:
        return "ok", show_file(Read(data))
    except Wrong as wrong:
        assert not wrong.either, (data[:200], wrong)
        return wrong.kind, wrong.at


def fnv(numbers):
    h = 0xCBF29CE484222325
    for n in numbers:
        for b in n.to_bytes(8, "little"):
            h = ((h ^ b) * 0x100000001B3) % 2**64
    return h


def swaps_digest():
    """One number for the answers to all swaps, and the places that SPEC.md leaves open."""
    open_ones, numbers = [], []
    for at, b, data in swapped():
        try:
            Read(data)
            numbers += [9, 0]
        except Wrong as wrong:
            if wrong.either:
                open_ones.append(at * 256 + b)
            else:
                numbers += [KINDS.index(wrong.kind), wrong.at]
    return fnv(numbers), open_ones, len(numbers) // 2


# ---------------------------------------------------------------------------------- writing the tests


def literal(data, language):
    """`data` as an expression of type bytes. Long runs of one piece are written as a repeat."""
    if run := re.search(rb"(\(|A\(|0)\1{999,}", data):
        piece, count = run[1], len(run[0]) // len(run[1])
        close = b")" if b")" * count in data else b""
        after = data[run.end() :].removeprefix(close * count)
        return f"repeated({text(data[: run.start()])}, {text(piece)}, {text(close)}, {count}{suffix(language)}, {text(after)})"
    if all(32 <= b < 127 or b == 10 for b in data) and b'"#' not in data:
        return f"plain({text(data)})"
    return f'hex("{data.hex()}")'


def suffix(language):
    return "u64" if language == "blood" else ""


def text(data):
    return 'r#"' + data.decode("ascii") + '"#'


def slug(name):
    return re.sub(r"[^a-z0-9]+", "_", name.lower().replace("*/", "star slash")).strip("_")


BLOOD_HEAD = '''namespace plasma

// Written by compare/step/cases.py. Change that file, not this one.

priv fn plain(text: str) -> Vec<u8> {
    let out = std.bytes.Bytes.with_capacity(text.len())
    out.push_str(text)
    out.into_vec()
}

priv fn hex(digits: str) -> Vec<u8> {
    let out: Vec<u8> = []
    let value = 0u8
    let half = false
    for b in std.bytes.of_str(digits) {
        let digit = if b <= '9' { b - '0' } else { b - 'a' + 10u8 }
        if half {
            out.push(value * 16u8 + digit)
        } else {
            value = digit
        }
        half = !half
    }
    out
}

priv fn repeated(before: str, piece: str, close: str, count: u64, after: str) -> Vec<u8> {
    let out = std.bytes.Bytes.with_capacity(0u64)
    out.push_str(before)
    for _ in 0u64..count {
        out.push_str(piece)
    }
    for _ in 0u64..count {
        out.push_str(close)
    }
    out.push_str(after)
    out.into_vec()
}

priv fn show_value(mut out: std.text.Builder, value: StepValue) {
    match value {
        .Null => out.push_str("$$"),
        .Derived => out.push_str("*"),
        .Ref(id) => out.push_str("#${id}"),
        .Integer(n) => out.push_str("i${n}"),
        .Real(x) => {
            out.push_str("r")
            out.push_hex(x.to_bits(), 16u64, .Lower)
        }
        .Text(text) => {
            out.push_str("'")
            for c in text.chars() {
                if c >= ' ' && c <= '~' && c != '\\'' && c != '"' {
                    out.push_char(c)
                } else {
                    out.push_str("{")
                    out.push_u64(c.to_u64())
                    out.push_str("}")
                }
            }
            out.push_str("'")
        }
        .Enum(name) => out.push_str(".$name."),
        .Binary(digits) => out.push_str("b$digits"),
        .List(items) => show_values(mut out, items.view_of()),
        .Typed { name, value: inner } => {
            out.push_str(name)
            show_values(mut out, inner.view_of())
        }
    }
}

priv fn show_values(mut out: std.text.Builder, values: [StepValue]) {
    out.push_str("(")
    for i in 0u64..values.len() {
        if i > 0u64 {
            out.push_str(",")
        }
        show_value(mut out, values[i])
    }
    out.push_str(")")
}

priv fn show_file(file: StepFile) -> str {
    let out = std.text.Builder.new()
    for record in file.header {
        if !out.is_empty() {
            out.push_str(";")
        }
        out.push_str(record.name)
        show_values(mut out, record.values.view_of())
    }
    for entity in file.entities {
        if !out.is_empty() {
            out.push_str(";")
        }
        out.push_str("#${entity.id}=")
        for i in 0u64..entity.records.len() {
            if i > 0u64 {
                out.push_str("&")
            }
            out.push_str(entity.records[i].name)
            show_values(mut out, entity.records[i].values.view_of())
        }
    }
    out.finish()
}

priv fn expect_file(bytes: Vec<u8>, wanted: str) {
    try {
        assert show_file(read_step(bytes)?) == wanted
    } catch {
        StepError { kind, at } => assert "${kind} at ${at}" == wanted,
    }
}

priv fn expect_error(bytes: Vec<u8>, wanted: StepErrorKind, wanted_at: u64) {
    let found: Option<StepError> = .None
    try {
        let _ = read_step(bytes)?
    } catch {
        error => found = .Some(error),
    }
    assert found == .Some(StepError { kind: wanted, at: wanted_at })
}

priv fn kind_number(kind: StepErrorKind) -> u64 {
    match kind {
        .UnexpectedEnd => 0u64,
        .UnexpectedCharacter => 1u64,
        .InvalidNumber => 2u64,
        .InvalidText => 3u64,
        .DuplicateId => 4u64,
        .TooDeep => 5u64,
    }
}

@overflow(wrap)
priv fn add_to_digest(mut digest: u64, number: u64) {
    for i in 0u64..8u64 {
        digest = (digest ^ ((number >> (i * 8u64)) & 255u64)) * 0x100000001B3u64
    }
}
'''

RUST_HEAD = '''// Written by compare/step/cases.py. Change that file, not this one.
use plasma_step::*;

fn plain(text: &str) -> Vec<u8> {
    text.into()
}

fn hex(digits: &str) -> Vec<u8> {
    (0..digits.len()).step_by(2).map(|i| u8::from_str_radix(&digits[i..i + 2], 16).unwrap()).collect()
}

fn repeated(before: &str, piece: &str, close: &str, count: usize, after: &str) -> Vec<u8> {
    [before, &piece.repeat(count), &close.repeat(count), after].concat().into()
}

fn show_value(value: &StepValue) -> String {
    match value {
        StepValue::Null => "$".into(),
        StepValue::Derived => "*".into(),
        StepValue::Ref(id) => format!("#{id}"),
        StepValue::Integer(n) => format!("i{n}"),
        StepValue::Real(x) => format!("r{:016x}", x.to_bits()),
        StepValue::Text(text) => {
            let shown: String = text
                .chars()
                .map(|c| match c {
                    '\\'' | '"' => format!("{{{}}}", u32::from(c)),
                    ' '..='~' => c.to_string(),
                    _ => format!("{{{}}}", u32::from(c)),
                })
                .collect();
            format!("'{shown}'")
        }
        StepValue::Enum(name) => format!(".{name}."),
        StepValue::Binary(digits) => format!("b{digits}"),
        StepValue::List(items) => show_values(items),
        StepValue::Typed { name, value } => format!("{name}({})", show_value(value)),
    }
}

fn show_values(values: &[StepValue]) -> String {
    format!("({})", values.iter().map(show_value).collect::<Vec<_>>().join(","))
}

fn show_record(record: &StepRecord) -> String {
    record.name.clone() + &show_values(&record.values)
}

fn show_file(file: &StepFile) -> String {
    let header = file.header.iter().map(show_record);
    let entities = file.entities.iter().map(|entity| {
        format!("#{}={}", entity.id, entity.records.iter().map(show_record).collect::<Vec<_>>().join("&"))
    });
    header.chain(entities).collect::<Vec<_>>().join(";")
}

fn expect_file(bytes: Vec<u8>, wanted: &str) {
    assert_eq!(show_file(&read_step(&bytes).unwrap()), wanted);
}

fn expect_error(bytes: Vec<u8>, kind: StepErrorKind, at: usize) {
    assert_eq!(read_step(&bytes).err(), Some(StepError { kind, at }));
}

fn add_to_digest(digest: &mut u64, number: u64) {
    for b in number.to_le_bytes() {
        *digest = (*digest ^ u64::from(b)).wrapping_mul(0x100000001B3);
    }
}
'''


def write_tests():
    digest, open_ones, count = swaps_digest()
    query = Read(QUERIES)
    blood, rust = [BLOOD_HEAD], [RUST_HEAD]

    def test(name, blood_lines, rust_lines):
        blood.append(f'test "{name}" {{\n' + "".join(f"    {line}\n" for line in blood_lines) + "}\n")
        rust.append(f"#[test]\nfn {slug(name)}() {{\n" + "".join(f"    {line}\n" for line in rust_lines) + "}\n")

    for name, files in READS.items():
        name = name.strip()
        lines = {"blood": [], "rust": []}
        for file in files:
            verdict, shown = answer(file)
            assert verdict == "ok", (name, file, verdict, shown)
            for language, end in (("blood", ""), ("rust", ";")):
                lines[language].append(f'expect_file({literal(file, language)}, r##"{shown}"##){end}')
        test(name.replace("\\", ""), lines["blood"], lines["rust"])
    for name, files in ERRORS.items():
        name = name.strip()
        lines = {"blood": [], "rust": []}
        for file in files:
            kind, at = answer(file)
            assert kind != "ok", (name, file)
            lines["blood"].append(f"expect_error({literal(file, 'blood')}, .{kind}, {at}u64)")
            lines["rust"].append(f"expect_error({literal(file, 'rust')}, StepErrorKind::{kind}, {at});")
        test(name.replace("\\", ""), lines["blood"], lines["rust"])

    # SPEC.md leaves the answer open for the ones in `skip`.
    open_cuts = []
    for cut in range(len(SMALL) - 1):
        try:
            Read(SMALL[:cut])
            raise AssertionError(cut)
        except Wrong as wrong:
            assert wrong.either or (wrong.kind, wrong.at) == ("UnexpectedEnd", cut), (cut, wrong)
            if wrong.either:
                open_cuts.append(cut)
    small_blood, small_rust = literal(SMALL, "blood"), literal(SMALL, "rust")
    test(
        "a file cut off anywhere has ended too soon",
        [
            f"let whole = {small_blood}",
            "let size = whole.len() - 1u64",
            f"let skip: Vec<u64> = [{', '.join(f'{n}u64' for n in open_cuts)}]",
            "for cut in 0u64..size {",
            "    if skip.contains(cut) {",
            "        continue",
            "    }",
            "    expect_error(whole[..cut].to_vec(), .UnexpectedEnd, cut)",
            "}",
        ],
        [
            f"let whole = {small_rust};",
            f"let skip = {open_cuts};",
            "for cut in (0..whole.len() - 1).filter(|cut| !skip.contains(cut)) {",
            "    expect_error(whole[..cut].to_vec(), StepErrorKind::UnexpectedEnd, cut);",
            "}",
        ],
    )
    skip_blood = ", ".join(f"{n}u64" for n in open_ones)
    skip_rust = ", ".join(map(str, open_ones))
    test(
        "any one byte changed gives the right error",
        [
            f"let whole = {small_blood}",
            f"let skip: Vec<u64> = [{skip_blood}]",
            f'let swaps = hex("{SWAPS.hex()}")',
            "let digest = 0xCBF29CE484222325u64",
            "let count = 0u64",
            "for at in 0u64..whole.len() {",
            "    let bytes = whole.clone()",
            "    for b in swaps {",
            "        if skip.contains(at * 256u64 + b.to_u64()) {",
            "            continue",
            "        }",
            "        bytes[at] = b",
            "        count += 1u64",
            "        try {",
            "            let _ = read_step(bytes)?",
            "            add_to_digest(mut digest, 9u64)",
            "            add_to_digest(mut digest, 0u64)",
            "        } catch {",
            "            StepError { kind, at: place } => {",
            "                add_to_digest(mut digest, kind_number(kind))",
            "                add_to_digest(mut digest, place)",
            "            }",
            "        }",
            "    }",
            "}",
            f"assert count == {count}u64",
            f"assert digest == {digest:#x}u64",
        ],
        [
            f"let whole = {small_rust};",
            f"let skip: [usize; {len(open_ones)}] = [{skip_rust}];",
            "let mut digest = 0xCBF29CE484222325u64;",
            "let mut count = 0;",
            "for at in 0..whole.len() {",
            "    let mut bytes = whole.clone();",
            f'    for b in hex("{SWAPS.hex()}") {{',
            "        if skip.contains(&(at * 256 + usize::from(b))) {",
            "            continue;",
            "        }",
            "        bytes[at] = b;",
            "        count += 1;",
            "        let (kind, place) = match read_step(&bytes) {",
            "            Ok(_) => (9, 0),",
            "            Err(error) => (error.kind as u64, error.at as u64),",
            "        };",
            "        add_to_digest(&mut digest, kind);",
            "        add_to_digest(&mut digest, place);",
            "    }",
            "}",
            f"assert_eq!(count, {count});",
            f"assert_eq!(digest, {digest:#x});",
        ],
    )
    walls = [n for n, records in query.entities if any(r[0] == "WALL" for r in records)]
    doors = [n for n, records in query.entities if any(r[0] == "DOOR" for r in records)]
    missing = missing_refs(query)
    b_list = lambda ids: "[" + ", ".join(f"{n}u64" for n in ids) + "]"
    test(
        "find an entity by its number",
        [
            f"let file = read_step({literal(QUERIES, 'blood')})?",
            "assert file.find(3u64) is .Some(entity) && entity.id == 3u64 && entity.records[0u64].name == \"POINT\"",
            "assert file.find(0u64) is .Some(entity) && entity.records[0u64].name == \"!WALL\"",
            "assert file.find(50u64) is .Some(entity) && entity.records.len() == 2u64",
            "assert file.find(1u64) is .None",
            "assert file.find(99u64) is .None",
            "assert file.find(u64.MAX) is .None",
        ],
        [
            f"let file = read_step(&{literal(QUERIES, 'rust')}).unwrap();",
            'assert_eq!(file.find(3).map(|e| (e.id, e.records[0].name.as_str())), Some((3, "POINT")));',
            'assert_eq!(file.find(0).map(|e| e.records[0].name.as_str()), Some("!WALL"));',
            "assert_eq!(file.find(50).map(|e| e.records.len()), Some(2));",
            "assert_eq!(file.find(1), None);",
            "assert_eq!(file.find(99), None);",
            "assert_eq!(file.find(u64::MAX), None);",
        ],
    )
    test(
        "numbers of all entities of a type",
        [
            f"let file = read_step({literal(QUERIES, 'blood')})?",
            f'assert file.ids_of_type("WALL") == {b_list(walls)}',
            f'assert file.ids_of_type("DOOR") == {b_list(doors)}',
            'assert file.ids_of_type("wall").is_empty()',
            'assert file.ids_of_type("LINK").is_empty()',
            'assert file.ids_of_type("").is_empty()',
        ],
        [
            f"let file = read_step(&{literal(QUERIES, 'rust')}).unwrap();",
            f'assert_eq!(file.ids_of_type("WALL"), {walls});',
            f'assert_eq!(file.ids_of_type("DOOR"), {doors});',
            'assert!(file.ids_of_type("wall").is_empty());',
            'assert!(file.ids_of_type("LINK").is_empty());',
            'assert!(file.ids_of_type("").is_empty());',
        ],
    )
    test(
        "references to nothing",
        [
            f"let file = read_step({literal(QUERIES, 'blood')})?",
            f"assert file.missing_refs() == {b_list(missing)}",
            f"let whole = read_step({literal(data(b'#1=A(#2);#2=A(#1);'), 'blood')})?",
            "assert whole.missing_refs().is_empty()",
        ],
        [
            f"let file = read_step(&{literal(QUERIES, 'rust')}).unwrap();",
            f"assert_eq!(file.missing_refs(), {missing});",
            f"let whole = read_step(&{literal(data(b'#1=A(#2);#2=A(#1);'), 'rust')}).unwrap();",
            "assert!(whole.missing_refs().is_empty());",
        ],
    )
    BLOOD_TESTS.write_text("\n".join(blood))
    RUST_TESTS.parent.mkdir(parents=True, exist_ok=True)
    RUST_TESTS.write_text("\n".join(rust))
    cases = sum(map(len, READS.values())) + sum(map(len, ERRORS.values()))
    print(f"wrote {len(blood) - 1} tests with {cases} files, {len(SMALL) - 1} cuts and {count} changed bytes")
    print(f"  {len(open_ones)} more changed bytes left out, because SPEC.md allows two answers there")


# ----------------------------------------------------------------------- the check with IfcOpenShell


def check():
    import ifcopenshell

    def same(ours, theirs, where):
        kind = ours[0]
        if kind == "null" or kind == "derived":
            assert theirs is None, (where, ours, theirs)
        elif kind == "ref":
            assert theirs.id() == ours[1], (where, ours, theirs)
        elif kind == "enum" and ours[1] in "TFU" and not isinstance(theirs, str):
            assert theirs is {"T": True, "F": False}[ours[1]], (where, ours, theirs)
        elif kind in ("integer", "real", "text", "enum"):
            assert theirs == ours[1] and (kind != "real" or isinstance(theirs, float)), (where, ours, theirs)
        elif kind == "binary":
            bits = "".join(f"{int(d, 16):04b}" for d in ours[1][1:])[int(ours[1][0]) :]
            assert theirs == bits, (where, ours, theirs)
        elif kind == "list":
            assert len(theirs) == len(ours[1]), (where, ours, theirs)
            for a, b in zip(ours[1], theirs):
                same(a, b, where)
        else:
            assert theirs.is_a().upper() == ours[1], (where, ours, theirs)
            same(ours[2], theirs.wrappedValue, where)

    def compare(data, name):
        ours, theirs = Read(data), ifcopenshell.file.from_string(data.decode())
        values = 0
        assert len(ours.entities) == len(list(theirs))
        for number, records in ours.entities:
            entity = theirs.by_id(number)
            assert entity.is_a().upper() == records[0][0]
            assert len(entity) == len(records[0][1])
            for i, value in enumerate(records[0][1]):
                same(value, entity[i], (name, number, i))
                values += 1
            assert [e.id() for e in theirs.by_type(entity.is_a(), include_subtypes=False)] == [
                n for n, r in ours.entities if r[0][0] == records[0][0]
            ]
        print(f"IfcOpenShell {ifcopenshell.version} agrees on {values} values of {len(ours.entities)} entities: {name}")

    compare(written_by_ifcopenshell(ifcopenshell), "a file that it wrote")
    texts = [b"''"]
    for name in READS:
        if "text" in name:
            for file in READS[name]:
                body = file.split(b"#1=A(", 1)[1].rsplit(b");ENDSEC;END", 1)[0]
                texts += re.findall(rb"'(?:\\S\\.|''|[^'\\]|\\(?!S\\))*'", body, re.S)
    # What IfcOpenShell reads in its own way: line ends in text, `\S\'` and the character 0. It drops
    # characters written directly in UTF-8, which only the newest edition of the standard allows, and characters from surrogate pairs.
    known = [t for t in texts if re.search(rb"\n|[^\x00-\x7f]|\\S\\'|\\X\\00|\\X2\\(0000|.*D[89AB])", t)]
    texts = [t for t in texts if t not in known]
    lines = [b"#%d=IFCDIRECTION((%s));" % (i + 1, b"1.,0.") for i in range(1)]
    for i, t in enumerate(texts):
        lines.append(b"#%d=IFCPROPERTYSINGLEVALUE(%s,$,IFCTEXT(%s),$);" % (i + 2, t, t))
    n = len(lines) + 2
    reals = b"1.,-0.5,1.5E-3,1.E3,0.1,0.30000000000000004,3.14159265358979323846264338327950288,9007199254740993.,1.7976931348623157E308,2.2250738585072011E-308"
    for r in reals.split(b","):
        lines.append(b"#%d=IFCPROPERTYSINGLEVALUE('r',$,IFCREAL(%s),$);" % (n, r))
        n += 1
    for v in (b"IFCBOOLEAN(.T.)", b"IFCBOOLEAN(.F.)", b"IFCINTEGER(-12)", b"IFCINTEGER(2147483647)", b"IFCBINARY(\"0AF\")", b"IFCBINARY(\"3B\")"):
        lines.append(b"#%d=IFCPROPERTYSINGLEVALUE('v',$,%s,$);" % (n, v))
        n += 1
    lines.append(b"#%d=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);" % n)
    head = b"ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n"
    compare(head + b"\n".join(lines) + b"\nENDSEC;\nEND-ISO-10303-21;\n", f"every kind of value, {len(texts)} texts")
    print(f"  {len(known)} texts left out: line ends, direct UTF-8, surrogate pairs, \\S\\' and character 0, which it reads in its own way")


def written_by_ifcopenshell(ifcopenshell):
    f = ifcopenshell.file(schema="IFC4")
    make = f.create_entity
    origin = make("IfcCartesianPoint", (0.0, 0.0, 0.0))
    axes = make("IfcAxis2Placement3D", origin, make("IfcDirection", (0.0, 0.0, 1.0)), make("IfcDirection", (1.0, 0.0, 0.0)))
    unit = make("IfcSIUnit", None, "LENGTHUNIT", "MILLI", "METRE")
    make("IfcUnitAssignment", (unit, make("IfcSIUnit", None, "PLANEANGLEUNIT", None, "RADIAN")))
    storeys = []
    for i in range(12):
        where = make("IfcLocalPlacement", None, make("IfcAxis2Placement3D", make("IfcCartesianPoint", (i * 1.1, i / 3, i * 3.05e3)), None, None))
        storeys.append(make("IfcBuildingStorey", ifcopenshell.guid.compress(f"{i:032x}"), None, f"Étage {i} / {i}階 🏠", "it's \\ here", None, where, None, None, "ELEMENT", i * 3.05))
    for i in range(150):
        points = [make("IfcCartesianPoint", ((i * 7 + k * 13) % 101 / 7, (i * 3 - k * 5) / 11)) for k in range(5)]
        line = make("IfcPolyline", points + points[:1])
        area = make("IfcArbitraryClosedProfileDef", "AREA", None, line)
        make("IfcExtrudedAreaSolid", area, axes, make("IfcDirection", (0.0, 0.0, 1.0)), 2.7 + i / 1000)
        make("IfcPropertySet", ifcopenshell.guid.compress(f"{i + 5000:032x}"), None, "Pset_Raum", None, (
            make("IfcPropertySingleValue", "Größe", None, make("IfcAreaMeasure", i * 1.37), unit),
            make("IfcPropertySingleValue", "Load bearing", "a; b, (c)", make("IfcBoolean", i % 2 == 0), None),
            make("IfcPropertySingleValue", "Nr", None, make("IfcInteger", i - 75), None),
        ))
    return f.to_string().encode()


if __name__ == "__main__":
    write_tests()
    if "--check" in sys.argv[1:]:
        check()
