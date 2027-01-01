; SPDX-License-Identifier: Apache-2.0
;
; Drawing on the screen.
;
; The CPU reaches the video memory through I/O: port 8000h + column * 256 +
; row, where a column is 4 pixels and the leftmost pixel of a byte is in its
; two lowest bits. The game draws lines in pairs of pixels, so that x runs
; from 0 to 255 and a line is two pixels thick across: pair 0 of a byte is
; its low nibble, and pair 1 its high nibble.
;
; The routines take their arguments in the variables below, as C sets them.

	.module video
	.hd64

	.globl	_lx0, _ly0, _lx1, _ly1, _pen
	.globl	_pic, _ox, _oy, _flip
	.globl	_fx, _fy, _fw, _fh, _fv, _gc
	.globl	_line, _poly, _vfill, _vor, _glyph, _vget
	.globl	_font_video

; Rows above this are the status line, where the robots never draw.
YMIN = 38

	.area	_DATA
; A line from (_lx0, _ly0) to (_lx1, _ly1), in pairs and rows. The four
; bytes lie in this order.
_lx0:	.ds	1
_ly0:	.ds	1
_lx1:	.ds	1
_ly1:	.ds	1
; The level of the lines: FFh for 3, AAh for 2, 55h for 1, 0 to erase.
_pen:	.ds	1
; A line picture, its place, and whether it faces left.
_pic:	.ds	2
_ox:	.ds	1
_oy:	.ds	1
_flip:	.ds	1
; A block of bytes: column, row, width in bytes, height, value. _gc is a
; glyph code.
_fx:	.ds	1
_fy:	.ds	1
_fw:	.ds	1
_fh:	.ds	1
_fv:	.ds	1
_gc:	.ds	1
pp_x:	.ds	1
pp_y:	.ds	1
pp_ok:	.ds	1

	.area	_CODE

; Draws a line from (_lx0, _ly0) to (_lx1, _ly1) with the pen _pen.
_line:
	call	pen_setup
	ld	hl,(_lx0)
	ld	de,(_lx1)
	jp	line

; Draws a line from (L, H) to (E, D) in pairs and rows, with Bresenham's
; steps. The pixel pairs are set to the pen's level by
; A = A ^ ((A ^ pen) & mask), so that a line can erase what it drew. There
; is a loop for each octant pair; their constants are set in their code.
line:
	ld	a,d
	cp	h
	jr	nc,1$
	ex	de,hl			; now y0 <= y1
1$:	ld	a,d
	sub	h
	ld	c,a			; C = dy
	ld	a,e
	sub	l
	jr	c,ln_left
	ld	b,a			; B = adx
	cp	c
	jr	c,ln_ym_r
	ld	a,c
	ld	(xmr_dy),a
	ld	a,b
	ld	(xmr_adx),a
	ld	de,#xmr_loop
	jr	ln_count
ln_ym_r:
	ld	a,b
	ld	(ymr_adx),a
	ld	a,c
	ld	(ymr_dy),a
	ld	de,#ymr_loop
	jr	ln_count
ln_left:
	neg
	ld	b,a
	cp	c
	jr	c,ln_ym_l
	ld	a,c
	ld	(xml_dy),a
	ld	a,b
	ld	(xml_adx),a
	ld	de,#xml_loop
	jr	ln_count
ln_ym_l:
	ld	a,b
	ld	(yml_adx),a
	ld	a,c
	ld	(yml_dy),a
	ld	de,#yml_loop
	ld	b,c			; the count follows the longer side
ln_count:
	ld	a,b
	cp	c
	jr	nc,2$
	ld	a,c
2$:	; A = the longer side: A + 1 pixels, the error starts at A / 2.
	push	de
	exx
	ld	b,a
	inc	b
	exx
	srl	a
	push	af
	ld	c,h
	ld	a,l
	srl	a
	or	#0x80
	ld	b,a
	ld	e,#0
ln_e0 = . - 1
	jr	nc,3$
	ld	e,#0
ln_e1 = . - 1
3$:	pop	af
	ld	h,a
	ret				; to the loop

; Sets the loops up for the pen _pen. A line sets the bits of E in a byte
; (OR E), or clears them to erase (AND E). E holds the bits of the pair of
; the line: for pen P, P & 0Fh in pair 0 and P & F0h in pair 1; to erase,
; F0h and 0Fh. A step across turns E with XOR, and the two low bits of E
; tell which pair it is in.
pen_setup:
	ld	a,(_pen)
	or	a
	jr	z,1$
	ld	c,a
	and	#0x0f
	ld	(ln_e0),a
	ld	a,c
	and	#0xf0
	ld	(ln_e1),a
	ld	a,c			; the turn
	ld	bc,#0x28b3		; OR E; JR Z
	jr	2$
1$:	ld	a,#0xf0
	ld	(ln_e0),a
	ld	a,#0x0f
	ld	(ln_e1),a
	ld	a,#0xff
	ld	bc,#0x20a3		; AND E; JR NZ
2$:	; A: the turn, C: the opcode of the plot, B: JR Z (28h) or JR NZ (20h)
	; that a step right takes past INC B when the pair is still in the same
	; byte; a step left uses the other one.
	ld	(xmr_k),a
	ld	(xml_k),a
	ld	(ymr_k),a
	ld	(yml_k),a
	ld	a,c
	ld	(xmr_op),a
	ld	(xml_op),a
	ld	(ymr_op),a
	ld	(yml_op),a
	ld	a,b
	ld	(xmr_jr),a
	ld	(ymr_jr),a
	xor	#0x08			; JR Z <-> JR NZ
	ld	(xml_jr),a
	ld	(yml_jr),a
	ret

xmr_loop:
	in	a,(c)
xmr_op:
	or	e
	out	(c),a
	ld	a,e
	xor	#0
xmr_k = . - 1
	ld	e,a
	and	#3
xmr_jr:
	jr	z,.+3
	inc	b
	ld	a,h
	sub	#0
xmr_dy = . - 1
	jr	nc,xmr_a
	add	a,#0
xmr_adx = . - 1
	inc	c
xmr_a:	ld	h,a
	exx
	dec	b
	exx
	jr	nz,xmr_loop
	ret

xml_loop:
	in	a,(c)
xml_op:
	or	e
	out	(c),a
	ld	a,e
	xor	#0
xml_k = . - 1
	ld	e,a
	and	#3
xml_jr:
	jr	z,.+3
	dec	b
	ld	a,h
	sub	#0
xml_dy = . - 1
	jr	nc,xml_a
	add	a,#0
xml_adx = . - 1
	inc	c
xml_a:	ld	h,a
	exx
	dec	b
	exx
	jr	nz,xml_loop
	ret

ymr_loop:
	in	a,(c)
ymr_op:
	or	e
	out	(c),a
	inc	c
	ld	a,h
	sub	#0
ymr_adx = . - 1
	jr	nc,ymr_a
	add	a,#0
ymr_dy = . - 1
	ld	h,a
	ld	a,e
	xor	#0
ymr_k = . - 1
	ld	e,a
	and	#3
ymr_jr:
	jr	z,.+3
	inc	b
	exx
	dec	b
	exx
	jr	nz,ymr_loop
	ret
ymr_a:	ld	h,a
	exx
	dec	b
	exx
	jr	nz,ymr_loop
	ret

yml_loop:
	in	a,(c)
yml_op:
	or	e
	out	(c),a
	inc	c
	ld	a,h
	sub	#0
yml_adx = . - 1
	jr	nc,yml_a
	add	a,#0
yml_dy = . - 1
	ld	h,a
	ld	a,e
	xor	#0
yml_k = . - 1
	ld	e,a
	and	#3
yml_jr:
	jr	z,.+3
	dec	b
	exx
	dec	b
	exx
	jr	nz,yml_loop
	ret
yml_a:	ld	h,a
	exx
	dec	b
	exx
	jr	nz,yml_loop
	ret

; Draws the line picture at _pic with its origin at (_ox, _oy), mirrored
; when _flip is set, with the pen _pen. A line with an end off the screen
; or in the status line is left out. The origin must be on the screen.
_poly:
	call	pen_setup
	ld	a,(_ox)
	ld	(pp_ox),a
	ld	a,(_oy)
	ld	(pp_oy),a
	ld	hl,#0			; two nops
	ld	a,(_flip)
	or	a
	jr	z,1$
	ld	hl,#0x44ed		; neg
1$:	ld	(pp_neg),hl
	ld	hl,(_pic)
pp_up:
	xor	a
	ld	(pp_ok),a
pp_next:
	ld	a,(hl)
	inc	hl
	cp	#0x81			; the end
	ret	z
	cp	#0x80			; the pen goes up
	jr	nz,pp_point
	inc	hl
	jr	pp_up
pp_point:
pp_neg:	nop
	nop
	; x = ox + A, on the screen when the carry equals the sign of A.
	ld	c,a
	add	a,#0
pp_ox = . - 1
	ld	d,a
	sbc	a,a
	xor	c
	jp	m,pp_off_x
	; y = oy - the stored y, on the screen when the borrow equals its
	; sign, and below the status line.
	ld	c,(hl)
	inc	hl
	ld	a,#0
pp_oy = . - 1
	sub	c
	ld	e,a
	sbc	a,a
	xor	c
	jp	m,pp_up
	ld	a,e
	cp	#YMIN
	jr	c,pp_up
	ld	a,(pp_ok)
	or	a
	jr	z,2$
	push	hl
	push	de
	ld	hl,(pp_x)		; L = x0, H = y0
	ld	a,e
	ld	e,d
	ld	d,a			; E = x1, D = y1
	call	line
	pop	de
	pop	hl
2$:	ld	a,d
	ld	(pp_x),a
	ld	a,e
	ld	(pp_y),a
	ld	a,#1
	ld	(pp_ok),a
	jr	pp_next
pp_off_x:
	inc	hl
	jr	pp_up

; Fills a block of bytes with _fv.
_vfill:
	ld	a,(_fw)
	or	a
	ret	z
	ld	d,a
	ld	a,(_fx)
	or	#0x80
	ld	b,a
	ld	a,(_fv)
	ld	h,a
1$:	ld	a,(_fy)
	ld	c,a
	ld	a,(_fh)
	ld	e,a
	ld	a,h
2$:	out	(c),a
	inc	c
	dec	e
	jr	nz,2$
	inc	b
	dec	d
	jr	nz,1$
	ret

; Sets the bits of _fv in a block of bytes.
_vor:
	ld	a,(_fw)
	or	a
	ret	z
	ld	d,a
	ld	a,(_fx)
	or	#0x80
	ld	b,a
	ld	a,(_fv)
	ld	h,a
1$:	ld	a,(_fy)
	ld	c,a
	ld	a,(_fh)
	ld	e,a
2$:	in	a,(c)
	or	h
	out	(c),a
	inc	c
	dec	e
	jr	nz,2$
	inc	b
	dec	d
	jr	nz,1$
	ret

; Reads the byte at column _fx, row _fy.
_vget:
	ld	a,(_fx)
	or	#0x80
	ld	b,a
	ld	a,(_fy)
	ld	c,a
	in	a,(c)
	ret

; Draws glyph _gc at column _fx, row _fy: 2 bytes by 8 rows, its pixels
; masked by _fv.
_glyph:
	ld	a,(_gc)
	dec	a
	ld	l,a
	ld	h,#0
	add	hl,hl
	add	hl,hl
	add	hl,hl
	add	hl,hl
	ld	de,#_font_video
	add	hl,de
	ld	a,(_fx)
	or	#0x80
	ld	b,a
	ld	a,(_fy)
	ld	c,a
	ld	a,(_fv)
	ld	e,a
	ld	d,#8
1$:	ld	a,(hl)
	and	e
	out	(c),a
	inc	hl
	inc	b
	ld	a,(hl)
	and	e
	out	(c),a
	inc	hl
	dec	b
	inc	c
	dec	d
	jr	nz,1$
	ret
