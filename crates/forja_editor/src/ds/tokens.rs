//! Tokens do design system Brasa 2.0 (docs/EDITOR_THEME.md §2, sobre docs/DESIGN_SYSTEM.md §2). Unica porta de cor, tamanho e raio do editor.
//! Cores com transparencia ficam pre-multiplicadas, como o egui espera.
// A tabela vem inteira do design system; os paineis passam a usar cada token no F1.
#![allow(dead_code)]

use bevy_egui::egui::Color32;

/// Cor a partir de #rrggbb.
const fn hex(v: u32) -> Color32 { Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8) }
/// Cor com opacidade (0 a 255), ja pre-multiplicada.
const fn alpha(c: Color32, a: u8) -> Color32 {
    const fn m(x: u8, a: u8) -> u8 { ((x as u16 * a as u16 + 127) / 255) as u8 }
    Color32::from_rgba_premultiplied(m(c.r(), a), m(c.g(), a), m(c.b(), a), a)
}
/// Opacidade em porcentagem, de 0 a 100.
const fn pct(p: u16) -> u8 { ((p * 255 + 50) / 100) as u8 }

pub mod color {
    use super::*;
    pub const BG_APP: Color32 = hex(0x101113);
    pub const BG_SIDEBAR: Color32 = hex(0x16171A);
    pub const BG_PANEL: Color32 = hex(0x1A1B1F);
    pub const BG_ELEVATED: Color32 = hex(0x1D1F23);
    /// Campo preenchido, sem contorno.
    pub const BG_INPUT: Color32 = hex(0x222327);
    /// Fundo dos botoes secundarios e do egui: um degrau acima do campo, para o botao ter cara de botao.
    pub const BG_CONTROL: Color32 = hex(0x2A2B30);
    pub const BG_CONTROL_HOVER: Color32 = hex(0x33353B);
    pub const BG_HOVER: Color32 = alpha(Color32::WHITE, pct(6));
    pub const BG_ACTIVE: Color32 = alpha(Color32::WHITE, pct(9));
    /// Item escolhido (linha da arvore, aba em pilula, opcao do segmented): azul da marca cheio, texto
    /// branco (`ON_ACCENT`, 4,6:1). Decisao do usuario: nada de azul translucido.
    pub const BG_SELECTED: Color32 = ACCENT;

    /// Divisoria de 1 px entre paineis, sempre.
    pub const BORDER_SUBTLE: Color32 = hex(0x2A2B30);
    pub const BORDER_DEFAULT: Color32 = hex(0x2C2F35);
    /// Contorno de campo so com o mouse em cima; no foco vira o acento.
    pub const BORDER_INPUT: Color32 = hex(0x3A3C42);
    pub const BORDER_STRONG: Color32 = hex(0x82858D);

    pub const TEXT_PRIMARY: Color32 = hex(0xE4E5E9);
    pub const TEXT_SECONDARY: Color32 = hex(0xA1A4AB);
    pub const TEXT_MUTED: Color32 = hex(0x82868F);
    pub const TEXT_DISABLED: Color32 = hex(0x4A4D54);
    /// Icones neutros: cor so em estado (selecionado, erro, jogando).
    pub const ICON: Color32 = hex(0x8B8F98);

    /// Destaque azul (EDITOR_THEME §2.2a, decisao do usuario): botao primario, foco, selecao, progresso.
    pub const ACCENT: Color32 = hex(0x2F6FEB);
    pub const ACCENT_HOVER: Color32 = hex(0x3F7DF0);
    /// So para TEXTO azul sobre o fundo escuro (link), onde o azul da marca nao passa AA (3,9:1).
    /// Em fundo, linha, foco e selecao use sempre `ACCENT`.
    pub const ACCENT_TEXT: Color32 = hex(0x6CA0FF);
    /// So para marcar resultado de busca dentro do texto (codigo); selecao e `BG_SELECTED`.
    pub const ACCENT_MUTED: Color32 = alpha(ACCENT, pct(30));
    /// Texto sobre o destaque azul: branco (4,7:1).
    pub const ON_ACCENT: Color32 = Color32::WHITE;
    /// Texto sobre botoes de estado (verde, vermelho): texto claro nao passa AA.
    pub const ON_STATE: Color32 = hex(0x140A04);
    /// Texto e icone em cima de um item escolhido.
    pub const ON_SELECTED: Color32 = ON_ACCENT;
    /// Contorno de foco: azul da marca (3,9:1 sobre as laterais, acima dos 3:1 pedidos).
    pub const FOCUS_RING: Color32 = ACCENT;

    pub const SUCCESS: Color32 = hex(0x3FB97A);
    pub const WARNING: Color32 = hex(0xE5A84B);
    pub const DANGER: Color32 = hex(0xEF5B5B);
    pub const INFO: Color32 = hex(0x38BDF8);
    pub const AI: Color32 = hex(0xA78BFA);

    pub const AXIS: [Color32; 3] = [hex(0xEF5B5B), hex(0x3FB97A), hex(0x5B9BFF)];

    /// Realce de sintaxe do Rhai.
    pub mod syntax {
        use super::*;
        pub const KEYWORD: Color32 = hex(0xC792EA);
        pub const FUNCTION: Color32 = hex(0x82AAFF);
        pub const STRING: Color32 = hex(0xC3E88D);
        pub const NUMBER: Color32 = hex(0xF78C6C);
        pub const COMMENT: Color32 = hex(0x7A818E);
        pub const CONSTANT: Color32 = hex(0xFFCB6B);
        pub const OPERATOR: Color32 = TEXT_SECONDARY;
    }

    /// Pinos dos grafos, por tipo (DESIGN_UNITY_PARITY §3.3): as cores da sintaxe, sem cor nova.
    pub mod port {
        use super::*;
        pub const NUMBER: Color32 = TEXT_SECONDARY;
        pub const VEC2: Color32 = syntax::STRING;
        pub const VEC3: Color32 = syntax::CONSTANT;
        pub const COLOR: Color32 = syntax::KEYWORD;
        /// Pino quadrado.
        pub const TEXTURE: Color32 = syntax::FUNCTION;
    }
}

/// Tamanhos de texto em pontos (EDITOR_THEME §2.3).
pub mod text {
    /// Cabecalho de secao (caixa alta), barra de status e dicas.
    pub const CAPTION: f32 = 11.0;
    /// Rotulo de campo.
    pub const SMALL: f32 = 12.0;
    pub const BODY: f32 = 13.0;
    /// Titulo de dialogo.
    pub const TITLE: f32 = 15.0;
    /// Titulo da tela inicial.
    pub const HEADING: f32 = 22.0;
    pub const DISPLAY: f32 = 32.0;
    /// Numeros e codigo.
    pub const MONO: f32 = 12.0;
    /// Espaco extra entre letras do cabecalho de secao.
    pub const SECTION_TRACKING: f32 = 0.6;
}

/// Espacos em pontos (§2.3).
pub mod space {
    pub const S2: f32 = 2.0;
    pub const S4: f32 = 4.0;
    pub const S6: f32 = 6.0;
    pub const S8: f32 = 8.0;
    pub const S12: f32 = 12.0;
    pub const S16: f32 = 16.0;
    pub const S20: f32 = 20.0;
    pub const S24: f32 = 24.0;
    pub const S32: f32 = 32.0;
}

/// Raios de canto (§2.3).
pub mod radius {
    pub const XS: u8 = 4;
    pub const SM: u8 = 6;
    pub const MD: u8 = 8;
    pub const LG: u8 = 12;
    pub const FULL: u8 = 255;
}

/// Alturas e larguras fixas (§2.3).
pub mod size {
    pub const CONTROL_SM: f32 = 24.0;
    pub const CONTROL_MD: f32 = 28.0;
    pub const CONTROL_LG: f32 = 32.0;
    pub const ICON: f32 = 14.0;
    pub const ICON_BAR: f32 = 18.0;
    pub const TOOLBAR: f32 = 44.0;
    /// Espaco a esquerda da toolbar para os 3 botoes da janela do macOS.
    pub const TRAFFIC_LIGHTS: f32 = 78.0;
    pub const TAB_BAR: f32 = 32.0;
    pub const PANEL_HEADER: f32 = 32.0;
    pub const STATUS_BAR: f32 = 24.0;
    pub const ACTIVITY_BAR: f32 = 44.0;
    /// Linha da arvore.
    pub const ROW: f32 = 24.0;
    /// Linha do inspetor: rotulo a esquerda, valor a direita.
    pub const FIELD_ROW: f32 = 28.0;
    pub const LABEL_W: f32 = 96.0;
    /// Linha do acento na aba ativa, no item da activity bar e no selecionado.
    pub const INDICATOR: f32 = 2.0;
    pub const FOCUS_WIDTH: f32 = 2.0;
    pub const FOCUS_GAP: f32 = 2.0;
}

/// Sombras e tempos de animacao (§2.4).
pub mod motion {
    pub const HOVER_S: f32 = 0.12;
    pub const OPEN_S: f32 = 0.16;
}
pub mod shadow {
    /// (deslocamento y, desfoque, opacidade %)
    pub const POPOVER: (i8, u8, u16) = (8, 24, 40);
    pub const DIALOG: (i8, u8, u16) = (16, 48, 50);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transparencias_pre_multiplicadas() {
        assert_eq!(pct(6), 15);
        assert_eq!(color::BG_HOVER, Color32::from_rgba_premultiplied(15, 15, 15, 15));
        assert_eq!(color::BG_SELECTED, color::ACCENT, "selecao no azul da marca, sem transparencia");
        assert_eq!(color::ACCENT_MUTED.a(), 77);
        assert!(color::ACCENT_MUTED.b() <= 77);
    }
}
