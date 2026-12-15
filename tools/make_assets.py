#!/usr/bin/env python3
"""Gera assets/print.png (820x460) e assets/demo.gif com PIL, desenhando a
UI-objeto do agente com os dados fictícios da demo. Determinístico."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
W, H = 820, 460
SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"
SERIF_B = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
MONO_B = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"
def F(tam, tipo="sans"):
    cam = {"sans": SANS, "sansb": SANS_B, "serif": SERIF, "serifb": SERIF_B, "mono": MONO, "monob": MONO_B}[tipo]
    try:
        return ImageFont.truetype(cam, tam)
    except OSError:
        return ImageFont.load_default()
def txt(d, xy, s, tam=16, cor=(30,30,30), tipo="sans", anchor="la"):
    d.text(xy, s, font=F(tam, tipo), fill=cor, anchor=anchor)

def cena(t):
    img = Image.new("RGB", (W, H), (61, 56, 48)); d = ImageDraw.Draw(img)
    # grade em papel de jornal
    d.rounded_rectangle([40, 35, 580, 425], 3, fill=(246, 239, 221))
    txt(d, (310, 58), "ARA 576 — Rádio & TV", 26, (51,48,42), "serifb", "ma")
    d.line([65, 96, 555, 96], fill=(51,48,42), width=3)
    d.line([65, 102, 555, 102], fill=(51,48,42), width=1)
    txt(d, (310, 114), "GRADE DE PROGRAMAÇÃO · SEGUNDA", 12, (122,111,87), "sansb", "ma")
    linhas = [("06:00–08:00", "Jornal da Manhã", "42.000", "pronto"),
              ("08:00–11:00", "Manhã Musical", "35.500", "pronto"),
              ("11:00–12:30", "Esporte Total", "28.900", "pendente"),
              ("11:30–12:00", "Plantão Extra (!)", "31.200", "gravando"),
              ("12:30–15:00", "Tarde Sertaneja", "24.100", "pronto"),
              ("18:00–19:00", "Jornal da Noite", "51.300", "gravando")]
    n = max(1, int(t * 6.99))
    for i, (h, nome, aud, prod) in enumerate(linhas[:n]):
        y = 142 + i * 44
        if "(!)" in nome:
            d.rectangle([60, y - 6, 560, y + 30], fill=(243, 217, 212))
        txt(d, (70, y), h, 14, (51,48,42), "sansb")
        txt(d, (185, y), nome, 15, (51,48,42), "serifb")
        txt(d, (430, y), aud, 14, (51,48,42), "sans")
        txt(d, (555, y), prod, 13, (163,106,18) if prod == "pendente" else (90,106,70), "sansb", "ra")
        d.line([65, y + 32, 555, y + 32], fill=(221,208,174), width=1)
    # estúdio: letreiro + microfone
    d.rounded_rectangle([605, 35, 788, 425], 14, fill=(35, 32, 28))
    if int(t * 8) % 2 == 0:
        d.rounded_rectangle([642, 62, 751, 102], 5, fill=(163, 51, 39))
        txt(d, (696, 82), "● NO AR", 18, (255,255,255), "sansb", "mm")
    # microfone de estúdio
    d.rounded_rectangle([662, 140, 730, 250], 34, fill=(51,48,42), outline=(122,111,87), width=3)
    for y in range(162, 240, 18):
        d.line([676, y, 716, y], fill=(246,239,221), width=3)
    d.arc([640, 185, 752, 300], 0, 180, fill=(163,51,39), width=7)
    d.rectangle([690, 292, 702, 340], fill=(51,48,42))
    d.rounded_rectangle([648, 340, 744, 354], 6, fill=(51,48,42))
    txt(d, (696, 382), "conflito às 11:30", 14, (243,217,212), "sansb", "ma")
    txt(d, (696, 404), "2 produções pendentes", 13, (246,239,221), "sans", "ma")
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    cena(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [cena(i / 15) for i in range(16)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets/print.png e assets/demo.gif gerados")
if __name__ == "__main__":
    main()
