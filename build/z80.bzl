# SPDX-License-Identifier: Apache-2.0

"""Builds CP/M programs for the HD64180 from C and assembly, with SDCC."""

_SDCC = "@sdcc//:bin/sdcc"
_SDAS = "@sdcc//:bin/sdasz80"
_SDLD = "@sdcc//:bin/sdldz80"
_LIB = "@sdcc//:share/sdcc/lib/z180/z180.lib"

def _stem(path):
    return path.split("/")[-1].split(":")[-1].rsplit(".", 1)[0]

def z80_com(name, asm_srcs, c_srcs = [], hdrs = [], **kwargs):
    """A CP/M program, `name`.com, loaded at 100h.

    Args:
      name: the program name.
      asm_srcs: assembly sources for sdasz80. The first one fixes the order
        of the areas and starts at 100h.
      c_srcs: C sources for sdcc.
      hdrs: headers the C sources include; they are put next to each source.
      **kwargs: passed to the final rule.
    """
    rels = []
    for src in asm_srcs:
        stem = _stem(src)
        native.genrule(
            name = "{}_{}_rel".format(name, stem),
            srcs = [src],
            outs = ["{}_obj/{}.rel".format(name, stem), "{}_obj/{}.lst".format(name, stem)],
            cmd = " ".join([
                "D=$(RULEDIR)/{}_obj && mkdir -p $$D &&".format(name),
                "cp $(execpath {}) $$D/{}.s &&".format(src, stem),
                "$(execpath {}) -plosgffw $$D/{s}.rel $$D/{s}.s".format(_SDAS, s = stem),
            ]),
            tools = [_SDAS],
        )
        rels.append(":{}_obj/{}.rel".format(name, stem))
    for src in c_srcs:
        stem = _stem(src)
        native.genrule(
            name = "{}_{}_crel".format(name, stem),
            srcs = [src] + hdrs,
            outs = ["{}_obj/{}.rel".format(name, stem)],
            cmd = " ".join(
                ["D=$(RULEDIR)/{}_obj/{}_c && mkdir -p $$D &&".format(name, stem)] +
                ["cp $(execpath {}) $$D/{}.c &&".format(src, stem)] +
                ["cp $(execpath {}) $$D/ &&".format(h) for h in hdrs] +
                [
                    "$(execpath {}) -mz180 --opt-code-speed -c $$D/{s}.c -o $$D/{s}.rel &&".format(_SDCC, s = stem),
                    "cp $$D/{}.rel $@".format(stem),
                ],
            ),
            tools = [_SDCC, "@sdcc//:tools"],
        )
        rels.append(":{}_obj/{}.rel".format(name, stem))

    # The linker places the areas one after the other in the order in which
    # the first source names them, from the absolute header at 100h.
    native.genrule(
        name = name + "_ihx",
        srcs = rels + [_LIB],
        outs = [name + ".ihx", name + ".map"],
        cmd = " ".join([
            "$(execpath {})".format(_SDLD),
            "-n -m -w -i",
            "-b _CODE=0x104",
            "-k $$(dirname $(execpath {}))".format(_LIB),
            "-l z180",
            "$(execpath {}.ihx)".format(name),
            " ".join(["$(execpath {})".format(r) for r in rels]),
        ]),
        tools = [_SDLD],
    )
    native.genrule(
        name = name,
        srcs = [name + ".ihx"],
        outs = [name + ".com"],
        cmd = "$(execpath //tools:ihx2com) $< $@",
        tools = ["//tools:ihx2com"],
        **kwargs,
    )
