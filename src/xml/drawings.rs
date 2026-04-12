use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename = "xdr:wsDr")]
pub struct WsDrXml {
    #[serde(rename = "xdr:twoCellAnchor", default)]
    pub two_cell_anchors: Vec<TwoCellAnchorXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct TwoCellAnchorXml {
    #[serde(rename = "xdr:from")]
    pub from: MarkerXml,

    #[serde(rename = "xdr:to")]
    pub to: MarkerXml,

    #[serde(rename = "xdr:pic")]
    pub pic: PicXml,

    #[serde(rename = "xdr:clientData")]
    pub client_data: EmptyXml,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct MarkerXml {
    #[serde(rename = "xdr:col")]
    pub col: u32,
    #[serde(rename = "xdr:colOff")]
    pub col_off: u32,
    #[serde(rename = "xdr:row")]
    pub row: u32,
    #[serde(rename = "xdr:rowOff")]
    pub row_off: u32,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct PicXml {
    #[serde(rename = "xdr:nvPicPr")]
    pub nv_pic_pr: NvPicPrXml,

    #[serde(rename = "xdr:blipFill")]
    pub blip_fill: BlipFillXml,

    #[serde(rename = "xdr:spPr")]
    pub sp_pr: SpPrXml,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct NvPicPrXml {
    #[serde(rename = "xdr:cNvPr")]
    pub c_nv_pr: CNvPrXml,
    #[serde(rename = "xdr:cNvPicPr")]
    pub c_nv_pic_pr: CNvPicPrXml,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct CNvPrXml {
    #[serde(rename = "@id")]
    pub id: u32,
    #[serde(rename = "@name")]
    pub name: String,
    #[serde(rename = "@descr", skip_serializing_if = "Option::is_none")]
    pub descr: Option<String>,
    #[serde(rename = "a:extLst", skip_serializing_if = "Option::is_none")]
    pub ext_lst: Option<ExtLstXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct ExtLstXml {
    #[serde(rename = "a:ext")]
    pub ext: ExtXml,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct ExtXml {
    #[serde(rename = "@uri")]
    pub uri: String,
    #[serde(rename = "a16:creationId")]
    pub creation_id: CreationIdXml,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct CreationIdXml {
    #[serde(rename = "@xmlns:a16")]
    pub xmlns_a16: String,
    #[serde(rename = "@id")]
    pub id: String,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct CNvPicPrXml {
    #[serde(rename = "a:picLocks", skip_serializing_if = "Option::is_none")]
    pub pic_locks: Option<PicLocksXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct PicLocksXml {
    #[serde(rename = "@noChangeAspect")]
    pub no_change_aspect: u8,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct BlipFillXml {
    #[serde(rename = "a:blip")]
    pub blip: BlipXml,
    #[serde(rename = "a:stretch")]
    pub stretch: StretchXml,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct BlipXml {
    #[serde(rename = "@xmlns:r", default = "default_xmlns_r")]
    pub xmlns_r: String,

    #[serde(rename = "@r:embed")]
    pub embed: String,
}

fn default_xmlns_r() -> String {
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships".to_string()
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct StretchXml {
    #[serde(rename = "a:fillRect")]
    pub fill_rect: FillRectXml,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct FillRectXml {}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct SpPrXml {
    #[serde(rename = "a:prstGeom")]
    pub prst_geom: PrstGeomXml,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct PrstGeomXml {
    #[serde(rename = "@prst")]
    pub prst: String,
    #[serde(rename = "a:avLst")]
    pub av_lst: EmptyXml,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct EmptyXml {}
