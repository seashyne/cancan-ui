use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// RGBA color that serializes as a hex string such as `#3b82f6`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        text.parse()
    }

    pub fn to_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }
}

impl FromStr for Color {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let s = input.trim();
        let lower = s.to_ascii_lowercase();
        let named: Option<[u8; 4]> = match lower.as_str() {
            "transparent" => Some([0, 0, 0, 0]),
            "black" => Some([0, 0, 0, 255]),
            "white" => Some([255, 255, 255, 255]),
            "red" => Some([229, 57, 53, 255]),
            "green" => Some([67, 160, 71, 255]),
            "blue" => Some([30, 136, 229, 255]),
            "yellow" => Some([253, 216, 53, 255]),
            "orange" => Some([251, 140, 0, 255]),
            "purple" => Some([142, 36, 170, 255]),
            "cyan" => Some([0, 188, 212, 255]),
            "magenta" => Some([216, 27, 96, 255]),
            "gray" | "grey" => Some([128, 128, 128, 255]),
            "lightgray" | "lightgrey" => Some([236, 239, 241, 255]),
            "darkgray" | "darkgrey" => Some([66, 71, 82, 255]),
            _ => None,
        };
        if let Some(c) = named {
            return Ok(Self {
                r: c[0],
                g: c[1],
                b: c[2],
                a: c[3],
            });
        }

        if let Some(hex) = lower.strip_prefix('#') {
            if !hex.is_ascii() {
                return Err(format!("invalid color '{input}'"));
            }
            let byte = |i: usize| -> Result<u8, String> {
                u8::from_str_radix(&hex[i..i + 2], 16)
                    .map_err(|_| format!("invalid color '{input}'"))
            };
            return match hex.len() {
                3 => {
                    let mut out = [0u8; 3];
                    for (i, ch) in hex.chars().enumerate() {
                        let digit = ch
                            .to_digit(16)
                            .ok_or_else(|| format!("invalid color '{input}'"))?
                            as u8;
                        out[i] = digit * 17;
                    }
                    Ok(Self {
                        r: out[0],
                        g: out[1],
                        b: out[2],
                        a: 255,
                    })
                }
                6 => Ok(Self {
                    r: byte(0)?,
                    g: byte(2)?,
                    b: byte(4)?,
                    a: 255,
                }),
                8 => Ok(Self {
                    r: byte(0)?,
                    g: byte(2)?,
                    b: byte(4)?,
                    a: byte(6)?,
                }),
                _ => Err(format!("invalid color '{input}'")),
            };
        }

        Err(format!("invalid color '{input}'"))
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

impl Serialize for Color {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ColorVisitor;
        impl Visitor<'_> for ColorVisitor {
            type Value = Color;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a color name or hex string like #3b82f6")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                value.parse().map_err(E::custom)
            }
        }
        deserializer.deserialize_str(ColorVisitor)
    }
}

/// Cross-axis alignment of children inside a container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    Start,
    Center,
    End,
}

/// Main-axis distribution of children inside a container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Justify {
    Start,
    Center,
    End,
    SpaceBetween,
}

/// Visual and layout styling shared by every element.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Style {
    pub width: Option<f32>,
    pub height: Option<f32>,
    /// When `true` the element fills the remaining space of its parent.
    pub grow: Option<bool>,
    /// Uniform inner padding for containers.
    pub padding: Option<f32>,
    pub padding_x: Option<f32>,
    pub padding_y: Option<f32>,
    /// Spacing between children of a container.
    pub gap: Option<f32>,
    pub background: Option<Color>,
    /// Text / foreground color.
    pub foreground: Option<Color>,
    pub border: Option<Color>,
    pub border_width: Option<f32>,
    pub radius: Option<f32>,
    pub font_size: Option<f32>,
    pub bold: Option<bool>,
    pub align: Option<Align>,
    pub justify: Option<Justify>,
}

impl Style {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn width(mut self, value: f32) -> Self {
        self.width = Some(value);
        self
    }

    pub fn height(mut self, value: f32) -> Self {
        self.height = Some(value);
        self
    }

    pub fn grow(mut self) -> Self {
        self.grow = Some(true);
        self
    }

    pub fn padding(mut self, value: f32) -> Self {
        self.padding = Some(value);
        self
    }

    pub fn padding_x(mut self, value: f32) -> Self {
        self.padding_x = Some(value);
        self
    }

    pub fn padding_y(mut self, value: f32) -> Self {
        self.padding_y = Some(value);
        self
    }

    pub fn gap(mut self, value: f32) -> Self {
        self.gap = Some(value);
        self
    }

    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }

    pub fn border(mut self, color: Color, width: f32) -> Self {
        self.border = Some(color);
        self.border_width = Some(width);
        self
    }

    pub fn radius(mut self, value: f32) -> Self {
        self.radius = Some(value);
        self
    }

    pub fn font_size(mut self, value: f32) -> Self {
        self.font_size = Some(value);
        self
    }

    pub fn bold(mut self, value: bool) -> Self {
        self.bold = Some(value);
        self
    }

    pub fn align(mut self, value: Align) -> Self {
        self.align = Some(value);
        self
    }

    pub fn justify(mut self, value: Justify) -> Self {
        self.justify = Some(value);
        self
    }
}
