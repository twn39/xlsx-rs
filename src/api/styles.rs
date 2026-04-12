use crate::error::Result;
use crate::xml::styles::{
    AlignmentXml, BorderPrXml, BorderXml, BordersXml, CellStyleXfsXml, CellStyleXml, CellStylesXml,
    CellXfsXml, ColorXml, DxfXml, DxfsXml, EmptyXml, FillXml, FillsXml, FontXml, FontsXml, NameXml,
    NumFmtXml, NumFmtsXml, PatternFillXml, SizeXml, StyleSheetXml, TableStylesXml, XfXml,
};
use rustc_hash::FxHashMap;

pub struct StyleManager {
    num_fmts: Vec<NumFmtXml>,
    fonts: Vec<FontXml>,
    fonts_map: FxHashMap<FontXml, u32>,
    fills: Vec<FillXml>,
    fills_map: FxHashMap<FillXml, u32>,
    borders: Vec<BorderXml>,
    borders_map: FxHashMap<BorderXml, u32>,
    xfs: Vec<XfXml>,
    xfs_map: FxHashMap<XfXml, u32>,
    dxfs: Vec<DxfXml>,
    dxfs_map: FxHashMap<DxfXml, u32>,
}

impl Default for StyleManager {
    fn default() -> Self {
        Self::new()
    }
}

impl StyleManager {
    pub fn new() -> Self {
        let mut manager = Self {
            num_fmts: Vec::new(),
            fonts: Vec::new(),
            fonts_map: FxHashMap::default(),
            fills: Vec::new(),
            fills_map: FxHashMap::default(),
            borders: Vec::new(),
            borders_map: FxHashMap::default(),
            xfs: Vec::new(),
            xfs_map: FxHashMap::default(),
            dxfs: Vec::new(),
            dxfs_map: FxHashMap::default(),
        };

        // Default Font (ID 0)
        let default_font = FontXml {
            sz: Some(SizeXml {
                val: "11".to_string(),
            }),
            color: Some(ColorXml {
                rgb: Some("FF000000".to_string()),
            }),
            name: Some(NameXml {
                val: "Calibri".to_string(),
            }),
            ..Default::default()
        };
        manager.add_font(default_font);

        // Default Fills (ID 0, ID 1)
        manager.add_fill(FillXml {
            pattern_fill: Some(PatternFillXml {
                pattern_type: "none".to_string(),
                ..Default::default()
            }),
        });
        manager.add_fill(FillXml {
            pattern_fill: Some(PatternFillXml {
                pattern_type: "gray125".to_string(),
                ..Default::default()
            }),
        });

        // Default Border (ID 0)
        manager.add_border(BorderXml {
            left: None,
            right: None,
            top: None,
            bottom: None,
        });

        // Default cellXf (ID 0)
        manager.add_style(XfXml {
            num_fmt_id: Some(0),
            font_id: Some(0),
            fill_id: Some(0),
            border_id: Some(0),
            ..Default::default()
        });

        manager
    }

    pub fn from_xml_bytes(data: &[u8]) -> Result<Self> {
        let xml: StyleSheetXml = quick_xml::de::from_reader(data)?;

        let mut manager = Self {
            num_fmts: xml.num_fmts.map(|n| n.num_fmts).unwrap_or_default(),
            fonts: Vec::new(),
            fonts_map: FxHashMap::default(),
            fills: Vec::new(),
            fills_map: FxHashMap::default(),
            borders: Vec::new(),
            borders_map: FxHashMap::default(),
            xfs: Vec::new(),
            xfs_map: FxHashMap::default(),
            dxfs: Vec::new(),
            dxfs_map: FxHashMap::default(),
        };

        if let Some(f) = xml.fonts {
            for font in f.fonts {
                manager.add_font(font);
            }
        }
        if let Some(f) = xml.fills {
            for fill in f.fills {
                manager.add_fill(fill);
            }
        }
        if let Some(b) = xml.borders {
            for border in b.borders {
                manager.add_border(border);
            }
        }
        if let Some(x) = xml.cell_xfs {
            for xf in x.xfs {
                manager.add_style(xf);
            }
        }
        if let Some(d) = xml.dxfs {
            for dxf in d.dxfs {
                manager.add_dxf(dxf);
            }
        }

        Ok(manager)
    }

    pub fn to_xml_bytes(&self) -> Result<Vec<u8>> {
        let xml = StyleSheetXml {
            xmlns: "http://schemas.openxmlformats.org/spreadsheetml/2006/main".to_string(),
            num_fmts: if self.num_fmts.is_empty() {
                None
            } else {
                Some(NumFmtsXml {
                    count: Some(self.num_fmts.len()),
                    num_fmts: self.num_fmts.clone(),
                })
            },
            fonts: Some(FontsXml {
                count: Some(self.fonts.len()),
                fonts: self.fonts.clone(),
            }),
            fills: Some(FillsXml {
                count: Some(self.fills.len()),
                fills: self.fills.clone(),
            }),
            borders: Some(BordersXml {
                count: Some(self.borders.len()),
                borders: self.borders.clone(),
            }),
            dxfs: if self.dxfs.is_empty() {
                None
            } else {
                Some(DxfsXml {
                    count: Some(self.dxfs.len()),
                    dxfs: self.dxfs.clone(),
                })
            },
            cell_style_xfs: Some(CellStyleXfsXml {
                count: Some(1),
                xfs: vec![XfXml {
                    num_fmt_id: Some(0),
                    font_id: Some(0),
                    fill_id: Some(0),
                    border_id: Some(0),
                    ..Default::default()
                }],
            }),
            cell_xfs: Some(CellXfsXml {
                count: Some(self.xfs.len()),
                xfs: self.xfs.clone(),
            }),
            cell_styles: Some(CellStylesXml {
                count: Some(1),
                cell_styles: vec![CellStyleXml {
                    name: "Normal".to_string(),
                    xf_id: 0,
                    builtin_id: Some(0),
                }],
            }),
            table_styles: Some(TableStylesXml {
                count: 0,
                default_table_style: "TableStyleMedium9".to_string(),
                default_pivot_style: "PivotStyleLight16".to_string(),
            }),
        };

        let mut buf = String::new();
        buf.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
        buf.push('\n');
        quick_xml::se::to_writer(&mut buf, &xml)?;
        Ok(buf.into_bytes())
    }

    pub fn add_num_fmt(&mut self, format_code: &str) -> u32 {
        let id = 164 + self.num_fmts.len() as u32; // Custom formats start at 164 in Excel
        self.num_fmts.push(NumFmtXml {
            num_fmt_id: id,
            format_code: format_code.to_string(),
        });
        id
    }

    pub fn add_font(&mut self, font: FontXml) -> u32 {
        if let Some(&id) = self.fonts_map.get(&font) {
            return id;
        }
        let id = self.fonts.len() as u32;
        self.fonts_map.insert(font.clone(), id);
        self.fonts.push(font);
        id
    }

    pub fn add_fill(&mut self, fill: FillXml) -> u32 {
        if let Some(&id) = self.fills_map.get(&fill) {
            return id;
        }
        let id = self.fills.len() as u32;
        self.fills_map.insert(fill.clone(), id);
        self.fills.push(fill);
        id
    }

    pub fn add_border(&mut self, border: BorderXml) -> u32 {
        if let Some(&id) = self.borders_map.get(&border) {
            return id;
        }
        let id = self.borders.len() as u32;
        self.borders_map.insert(border.clone(), id);
        self.borders.push(border);
        id
    }

    /// Add a style to the manager, returning the newly created style_id that can be mapped to Cell
    pub fn add_style(&mut self, xf: XfXml) -> u32 {
        if let Some(&id) = self.xfs_map.get(&xf) {
            return id;
        }
        let id = self.xfs.len() as u32;
        self.xfs_map.insert(xf.clone(), id);
        self.xfs.push(xf);
        id
    }

    /// Add a differential formatting record (dxf) and return its dxfId
    pub fn add_dxf(&mut self, dxf: DxfXml) -> u32 {
        if let Some(&id) = self.dxfs_map.get(&dxf) {
            return id;
        }
        let id = self.dxfs.len() as u32;
        self.dxfs_map.insert(dxf.clone(), id);
        self.dxfs.push(dxf);
        id
    }
}

pub struct StyleBuilder<'a> {
    manager: &'a mut StyleManager,
    font: FontXml,
    fill: FillXml,
    border: BorderXml,
    alignment: AlignmentXml,
    format_code: Option<String>,

    has_custom_font: bool,
    has_custom_fill: bool,
    has_custom_border: bool,
    has_custom_alignment: bool,
}

impl<'a> StyleBuilder<'a> {
    pub fn new(manager: &'a mut StyleManager) -> Self {
        Self {
            manager,
            font: Default::default(),
            fill: Default::default(),
            border: Default::default(),
            alignment: Default::default(),
            format_code: None,

            has_custom_font: false,
            has_custom_fill: false,
            has_custom_border: false,
            has_custom_alignment: false,
        }
    }

    // --- Font Properties ---
    pub fn bold(mut self) -> Self {
        self.font.bold = Some(EmptyXml {});
        self.has_custom_font = true;
        self
    }

    pub fn italic(mut self) -> Self {
        self.font.italic = Some(EmptyXml {});
        self.has_custom_font = true;
        self
    }

    pub fn color(mut self, argb: &str) -> Self {
        self.font.color = Some(ColorXml {
            rgb: Some(argb.to_string()),
        });
        self.has_custom_font = true;
        self
    }

    pub fn size(mut self, sz: f64) -> Self {
        self.font.sz = Some(SizeXml {
            val: sz.to_string(),
        });
        self.has_custom_font = true;
        self
    }

    pub fn font_name(mut self, name: &str) -> Self {
        self.font.name = Some(NameXml {
            val: name.to_string(),
        });
        self.has_custom_font = true;
        self
    }

    // --- Number Format Properties ---
    pub fn number_format(mut self, format_code: &str) -> Self {
        self.format_code = Some(format_code.to_string());
        self
    }

    // --- Fill Properties ---
    pub fn bg_color(mut self, argb: &str) -> Self {
        self.fill.pattern_fill = Some(PatternFillXml {
            pattern_type: "solid".to_string(),
            fg_color: Some(ColorXml {
                rgb: Some(argb.to_string()),
            }),
            bg_color: None,
        });
        self.has_custom_fill = true;
        self
    }

    // --- Alignment Properties ---
    pub fn align(mut self, horizontal: &str, vertical: &str, wrap_text: bool) -> Self {
        self.alignment.horizontal = Some(horizontal.to_string());
        self.alignment.vertical = Some(vertical.to_string());
        if wrap_text {
            self.alignment.wrap_text = Some(1);
        }
        self.has_custom_alignment = true;
        self
    }

    // --- Border Properties ---
    pub fn border_left(mut self, style: &str, color_argb: &str) -> Self {
        self.border.left = Some(BorderPrXml {
            style: Some(style.to_string()),
            color: Some(ColorXml {
                rgb: Some(color_argb.to_string()),
            }),
        });
        self.has_custom_border = true;
        self
    }

    pub fn border_right(mut self, style: &str, color_argb: &str) -> Self {
        self.border.right = Some(BorderPrXml {
            style: Some(style.to_string()),
            color: Some(ColorXml {
                rgb: Some(color_argb.to_string()),
            }),
        });
        self.has_custom_border = true;
        self
    }

    pub fn border_top(mut self, style: &str, color_argb: &str) -> Self {
        self.border.top = Some(BorderPrXml {
            style: Some(style.to_string()),
            color: Some(ColorXml {
                rgb: Some(color_argb.to_string()),
            }),
        });
        self.has_custom_border = true;
        self
    }

    pub fn border_bottom(mut self, style: &str, color_argb: &str) -> Self {
        self.border.bottom = Some(BorderPrXml {
            style: Some(style.to_string()),
            color: Some(ColorXml {
                rgb: Some(color_argb.to_string()),
            }),
        });
        self.has_custom_border = true;
        self
    }

    /// Builds the format and registers it to the StyleManager, returning its `style_id`
    pub fn build(self) -> u32 {
        let mut xf = XfXml::default();

        if let Some(format_code) = self.format_code {
            xf.num_fmt_id = Some(self.manager.add_num_fmt(&format_code));
            xf.apply_number_format = Some(1);
        } else {
            xf.num_fmt_id = Some(0); // Default General
        }

        if self.has_custom_font {
            xf.font_id = Some(self.manager.add_font(self.font));
            xf.apply_font = Some(1);
        } else {
            xf.font_id = Some(0);
        }

        if self.has_custom_fill {
            xf.fill_id = Some(self.manager.add_fill(self.fill));
            xf.apply_fill = Some(1);
        } else {
            xf.fill_id = Some(0);
        }

        if self.has_custom_border {
            xf.border_id = Some(self.manager.add_border(self.border));
            xf.apply_border = Some(1);
        } else {
            xf.border_id = Some(0);
        }

        if self.has_custom_alignment {
            xf.alignment = Some(self.alignment);
            xf.apply_alignment = Some(1);
        }

        self.manager.add_style(xf)
    }
}

pub struct DxfStyleBuilder<'a> {
    manager: &'a mut StyleManager,
    font: Option<FontXml>,
    fill: Option<FillXml>,
}

impl<'a> DxfStyleBuilder<'a> {
    pub fn new(manager: &'a mut StyleManager) -> Self {
        Self {
            manager,
            font: None,
            fill: None,
        }
    }

    pub fn bold(mut self) -> Self {
        let mut font = self.font.unwrap_or_default();
        font.bold = Some(EmptyXml {});
        self.font = Some(font);
        self
    }

    pub fn italic(mut self) -> Self {
        let mut font = self.font.unwrap_or_default();
        font.italic = Some(EmptyXml {});
        self.font = Some(font);
        self
    }

    pub fn color(mut self, argb: &str) -> Self {
        let mut font = self.font.unwrap_or_default();
        font.color = Some(ColorXml {
            rgb: Some(argb.to_string()),
        });
        self.font = Some(font);
        self
    }

    pub fn bg_color(mut self, argb: &str) -> Self {
        let mut fill = self.fill.unwrap_or_default();
        fill.pattern_fill = Some(PatternFillXml {
            pattern_type: "".to_string(), // Keep empty as dxf does not use patternType
            fg_color: None,
            bg_color: Some(ColorXml {
                rgb: Some(argb.to_string()),
            }),
        });
        self.fill = Some(fill);
        self
    }

    /// Builds the format and registers it to the StyleManager, returning its `dxfId`
    pub fn build(self) -> u32 {
        let dxf = DxfXml {
            font: self.font,
            fill: self.fill,
            border: None,
        };

        self.manager.add_dxf(dxf)
    }
}
