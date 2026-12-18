//! Texturas comprimidas para o celular (peca 17): o arquivo .astc do astcenc vira KTX2, que o Bevy le direto
//! para a placa de video, sem descompactar. No app, a textura fica no mesmo caminho do PNG (images/x.png) com um
//! `images/x.png.meta` ao lado que manda o leitor de imagem tratar o arquivo como KTX2: nenhum script, cena ou
//! material muda. Quem gera e o `forja build` (forja_cli/src/textures.rs).

/// Bloco ASTC usado: 4x4 = 8 bits por pixel (RGBA sem compressao: 32), quase sem perda visivel. Blocos maiores (6x6)
/// so valem para lados multiplos do bloco: a placa de video recusa 256 / 6 (regra do WebGPU), e as texturas sao 2^n.
pub const BLOCK: (u32, u32) = (4, 4);

/// A textura pode ir para a placa de video comprimida: lados multiplos do bloco.
pub fn fits(w: u32, h: u32) -> bool { w > 0 && h > 0 && w.is_multiple_of(BLOCK.0) && h.is_multiple_of(BLOCK.1) }

/// `.meta` do Bevy ao lado da textura: o leitor de imagem le o arquivo como KTX2 (o nome continua .png).
/// O formato e o do `AssetMeta` do Bevy 0.20; o teste do forja_runtime confere que o Bevy aceita.
pub fn meta(srgb: bool) -> String {
    format!(r#"(
    meta_format_version: "1.0",
    asset: Load(
        loader: "bevy_image::image_loader::ImageLoader",
        settings: (
            format: Format(Ktx2),
            texture_format: None,
            is_srgb: {srgb},
            sampler: Default,
            asset_usage: ("MAIN_WORLD | RENDER_WORLD"),
        ),
    ),
)
"#)
}

/// VkFormat do bloco ASTC (tabela do Vulkan: 4x4 = 157, um par UNORM/SRGB por tamanho).
fn vk_format(block: (u32, u32), srgb: bool) -> Option<u32> {
    const SIZES: [(u32, u32); 14] = [(4, 4), (5, 4), (5, 5), (6, 5), (6, 6), (8, 5), (8, 6), (8, 8), (10, 5), (10, 6), (10, 8), (10, 10), (12, 10), (12, 12)];
    SIZES.iter().position(|b| *b == block).map(|i| 157 + 2 * i as u32 + srgb as u32)
}

/// Le o cabecalho do .astc do astcenc: (bloco, largura, altura) e os blocos.
/// Bloco, largura, altura e os blocos de um .astc.
pub type Astc<'a> = ((u32, u32), u32, u32, &'a [u8]);
pub fn parse_astc(b: &[u8]) -> Result<Astc<'_>, String> {
    if b.len() < 16 || b[0..4] != [0x13, 0xAB, 0xA1, 0x5C] { return Err("invalid .astc file".into()); }
    let n3 = |i: usize| b[i] as u32 | (b[i + 1] as u32) << 8 | (b[i + 2] as u32) << 16;
    let (bw, bh, bd) = (b[4] as u32, b[5] as u32, b[6] as u32);
    let (w, h, d) = (n3(7), n3(10), n3(13));
    if bd != 1 || d != 1 { return Err("3D textures are not supported".into()); }
    let need = w.div_ceil(bw) as usize * h.div_ceil(bh) as usize * 16;
    let data = &b[16..];
    if data.len() != need { return Err(format!("the .astc file is cut short: {} bytes, expected {need}", data.len())); }
    Ok(((bw, bh), w, h, data))
}

/// KTX2 com um nivel, sem supercompressao, a partir do .astc do astcenc.
pub fn ktx2_from_astc(astc: &[u8], srgb: bool) -> Result<Vec<u8>, String> {
    let (block, w, h, data) = parse_astc(astc)?;
    let vk = vk_format(block, srgb).ok_or_else(|| format!("bloco ASTC {}x{} desconhecido", block.0, block.1))?;
    let mut o: Vec<u8> = vec![0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A];
    let u32le = |o: &mut Vec<u8>, v: u32| o.extend_from_slice(&v.to_le_bytes());
    let u64le = |o: &mut Vec<u8>, v: u64| o.extend_from_slice(&v.to_le_bytes());
    // vkFormat, typeSize, largura, altura, profundidade, camadas, faces, niveis, supercompressao
    for v in [vk, 1, w, h, 0, 0, 1, 1, 0] { u32le(&mut o, v); }
    // Descritor (DFD) basico do ASTC: 4 bytes de tamanho total + um bloco de 24 + 16 (uma amostra).
    const DFD_AT: u32 = 80 + 24;
    const DFD_LEN: u32 = 4 + 24 + 16;
    let data_at = (DFD_AT + DFD_LEN).div_ceil(16) as u64 * 16;
    for v in [DFD_AT, DFD_LEN, 0, 0] { u32le(&mut o, v); }
    u64le(&mut o, 0);
    u64le(&mut o, 0);
    // Nivel 0: onde comeca, tamanho, tamanho sem supercompressao.
    for v in [data_at, data.len() as u64, data.len() as u64] { u64le(&mut o, v); }
    u32le(&mut o, DFD_LEN);
    u32le(&mut o, 0); // vendorId 0, descriptorType 0
    u32le(&mut o, 2 | (40 << 16)); // versao 2, tamanho do bloco 40
    // modelo de cor 162 (ASTC), primarias BT.709, transferencia sRGB (2) ou linear (1), sem flags
    o.extend_from_slice(&[162, 1, if srgb { 2 } else { 1 }, 0]);
    o.extend_from_slice(&[(block.0 - 1) as u8, (block.1 - 1) as u8, 0, 0]);
    o.extend_from_slice(&[16, 0, 0, 0, 0, 0, 0, 0]); // bytes por plano
    // Amostra: bits 0..127, canal 0, posicao 0, de 0 a 0xFFFFFFFF.
    u32le(&mut o, 127 << 16);
    u32le(&mut o, 0);
    u32le(&mut o, 0);
    u32le(&mut o, u32::MAX);
    o.resize(data_at as usize, 0);
    o.extend_from_slice(data);
    Ok(o)
}

/// Memoria na placa de video: (sem compressao RGBA8, com ASTC no bloco), em bytes, de uma textura w x h.
pub fn gpu_bytes(w: u32, h: u32) -> (u64, u64) {
    (w as u64 * h as u64 * 4, w.div_ceil(BLOCK.0) as u64 * h.div_ceil(BLOCK.1) as u64 * 16)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// .astc de 13 x 7 pixels em 6x6: 3 x 2 blocos.
    pub fn sample() -> Vec<u8> {
        let mut b = vec![0x13, 0xAB, 0xA1, 0x5C, 6, 6, 1, 13, 0, 0, 7, 0, 0, 1, 0, 0];
        b.extend(std::iter::repeat_n(0xFC, 6 * 16));
        b
    }
    #[test]
    fn astc_vira_ktx2() {
        let k = ktx2_from_astc(&sample(), true).unwrap();
        assert_eq!(&k[0..12], &[0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A]);
        assert_eq!(u32::from_le_bytes(k[12..16].try_into().unwrap()), 166, "ASTC_6x6_SRGB_BLOCK");
        assert_eq!(k.len() % 16, 0);
        assert_eq!(k.len(), 160 + 96);
        assert_eq!(vk_format((4, 4), false), Some(157));
        assert_eq!(vk_format((12, 12), true), Some(184));
        assert!(ktx2_from_astc(&sample()[..40], true).is_err(), "cortado");
        assert_eq!(gpu_bytes(512, 512), (1_048_576, 262_144));
        assert!(fits(256, 512) && !fits(250, 256));
    }
}
