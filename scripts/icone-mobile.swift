// Gera assets/icon-mobile.png a partir de assets/icon.png: quadrado cheio, sem transparencia,
// como o iPhone e o Android pedem. Uso: swift -O scripts/icone-mobile.swift assets/icon.png assets/icon-mobile.png
// Bigorna em quadrado cheio e opaco: recorta o "azulejo" do icone e pinta os cantos com a cor dele.
import Foundation
import CoreGraphics
import ImageIO
import UniformTypeIdentifiers
let a = CommandLine.arguments
let src = CGImageSourceCreateWithURL(URL(fileURLWithPath: a[1]) as CFURL, nil)!
let img = CGImageSourceCreateImageAtIndex(src, 0, nil)!
let w = img.width, h = img.height
let cs = CGColorSpaceCreateDeviceRGB()
var px = [UInt8](repeating: 0, count: w * h * 4)
let rd = CGContext(data: &px, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4, space: cs, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
rd.draw(img, in: CGRect(x: 0, y: 0, width: w, height: h))
func at(_ x: Int, _ y: Int) -> (Int, Int, Int, Int) { let i = (y * w + x) * 4; return (Int(px[i]), Int(px[i+1]), Int(px[i+2]), Int(px[i+3])) }
// Caixa do azulejo: linhas e colunas do meio com alfa quase cheio.
var (x0, x1, y0, y1) = (w, 0, h, 0)
for x in 0..<w where at(x, h/2).3 > 250 { x0 = min(x0, x); x1 = max(x1, x) }
for y in 0..<h where at(w/2, y).3 > 250 { y0 = min(y0, y); y1 = max(y1, y) }
print("azulejo", x0, x1, y0, y1)
// Coloca o icone em tamanho natural no centro de 1024x1024 e estende o miolo do azulejo ate os
// cantos: cada ponto fora do miolo copia a cor do ponto mais proximo da borda de dentro (sem emenda).
// A bigorna fica em ~62% da largura, dentro da area segura do icone redondo do Android (66%).
let inset = 48, rad = 140.0
let out = 1024
let dx = out/2 - (x0 + x1)/2, dy = out/2 - (y0 + y1)/2
var o = [UInt8](repeating: 0, count: out * out * 4)
let l = Double(x0 + inset + dx), r = Double(x1 - inset + dx), t = Double(y0 + inset + dy), b = Double(y1 - inset + dy)
func src(_ x: Int, _ y: Int) -> Int { (min(max(y - dy, 0), h - 1) * w + min(max(x - dx, 0), w - 1)) * 4 }
for y in 0..<out { for x in 0..<out {
    let (px_, py_) = (Double(x) + 0.5, Double(y) + 0.5)
    let qx = min(max(px_, l + rad), r - rad), qy = min(max(py_, t + rad), b - rad)
    let (ex, ey) = (px_ - qx, py_ - qy); let d = (ex * ex + ey * ey).squareRoot()
    var (sx, sy) = (x, y)
    if d > rad - 1 { let k = (rad - 1) / d; sx = Int(qx + ex * k); sy = Int(qy + ey * k) }
    let i = src(sx, sy), j = (y * out + x) * 4
    o[j] = px[i]; o[j+1] = px[i+1]; o[j+2] = px[i+2]; o[j+3] = 255
} }
let ctx = CGContext(data: &o, width: out, height: out, bitsPerComponent: 8, bytesPerRow: out * 4, space: cs, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!
let dst = CGImageDestinationCreateWithURL(URL(fileURLWithPath: a[2]) as CFURL, UTType.png.identifier as CFString, 1, nil)!
CGImageDestinationAddImage(dst, ctx.makeImage()!, nil)
CGImageDestinationFinalize(dst)
