; SPDX-License-Identifier: Apache-2.0
;
; The start of the program: CP/M loads it at 100h. This file also fixes the
; order of the areas, so that the linker lays them out one after the other.

	.module crt0
	.hd64

	.globl	_main
	.globl	s__INITIALIZER
	.globl	l__INITIALIZER
	.globl	s__INITIALIZED
	.globl	s__DATA
	.globl	s__BUFFERS

	.area	_HEADER (ABS)
	.org	0x100
	jp	start

	; The order of the areas in memory.
	.area	_CODE
	.area	_HOME
	.area	_GSINIT
	.area	_GSFINAL
	.area	_INITIALIZER
	.area	_INITIALIZED
	.area	_DATA
	.area	_BSS
	.area	_HEAP
	.area	_BUFFERS

	.area	_CODE
start:
	; The stack sits under the BDOS, whose address CP/M keeps at 0006h.
	ld	hl,(6)
	ld	l,#0
	ld	sp,hl
	; The variables that C gives a value get it from their copy.
	ld	bc,#l__INITIALIZER
	ld	a,b
	or	c
	jr	z,1$
	ld	hl,#s__INITIALIZER
	ld	de,#s__INITIALIZED
	ldir
1$:	; The other variables start as zeros: all from _DATA to the end.
	ld	hl,#s__DATA
	ld	bc,#s__BUFFERS
2$:	ld	(hl),#0
	inc	hl
	ld	a,l
	cp	c
	jr	nz,2$
	ld	a,h
	cp	b
	jr	nz,2$
	call	gsinit
	call	_main
	jp	0

	.area	_GSINIT
gsinit:
	.area	_GSFINAL
	ret

	.area	_BUFFERS
	; The end of the program's memory.
