; SPDX-License-Identifier: Apache-2.0
;
; The timer, the keyboard and the sound chip.

	.module sys
	.hd64

	.globl	_timer_init, _tick_wait, _getkey, _kbd_send, _kb
	.globl	_ay, _ayr, _ayv

; The game runs in ticks of 90 ms: timer 1 of the HD64180 (PRT1) counts
; down at the clock / 20 and sets its flag every tick. The interrupt of the
; timer stays off, and timer 0 is left as it is.
PRT_TICKS = 6144000 / 20 * 90 / 1000
TCR = 0x10			; timer control: bit 1 runs timer 1, bit 7 its flag
TMDR1L = 0x14			; timer 1 count
TMDR1H = 0x15
RLDR1L = 0x16			; timer 1 reload
RLDR1H = 0x17

STAT1 = 0x05			; ASCI channel 1 status; bit 1: ready to send
TDR1 = 0x07			; ASCI channel 1 data out, to the keyboard

AY_SEL = 0xfc
AY_DATA = 0xf4

	.area	_DATA
_kb:	.ds	1		; the byte for _kbd_send
_ayr:	.ds	1		; the register and value for _ay
_ayv:	.ds	1

	.area	_CODE

_timer_init:
	ld	a,#<(PRT_TICKS - 1)
	out0	(RLDR1L),a
	out0	(TMDR1L),a
	ld	a,#>(PRT_TICKS - 1)
	out0	(RLDR1H),a
	out0	(TMDR1H),a
	in0	a,(TCR)
	and	#0x1f			; no interrupt from timer 1
	or	#0x02
	out0	(TCR),a
	ret

; Waits for the end of this tick. A tick that took longer goes on at once.
_tick_wait:
	in0	a,(TCR)
	bit	7,a
	jr	z,_tick_wait
	in0	a,(TMDR1L)		; reading the count after TCR clears the flag
	ret

; Returns the next key code, or 0 when no key waits.
_getkey:
	push	ix
	push	iy
	ld	c,#6
	ld	e,#0xff
	call	5
	pop	iy
	pop	ix
	ret

; Sends _kb to the keyboard. Gives up after a while when the line is not
; ready, as on a machine without this keyboard.
_kbd_send:
	ld	hl,#2000		; a byte takes about 1 ms at 9600 baud
1$:	in0	a,(STAT1)
	and	#2
	jr	nz,2$
	dec	hl
	ld	a,h
	or	l
	jr	nz,1$
	ret
2$:	ld	a,(_kb)
	out0	(TDR1),a
	ret

; Writes _ayv to register _ayr of the sound chip. OUT0 keeps the upper half of
; the port address at 0. OUT would put the value there, and from 80h up that is
; the video memory.
_ay:
	ld	a,(_ayr)
	out0	(AY_SEL),a
	ld	a,(_ayv)
	out0	(AY_DATA),a
	ret
