use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename = "c:chartSpace")]
pub struct ChartSpaceXml {
    #[serde(rename = "@xmlns:c")]
    pub xmlns_c: String,
    #[serde(rename = "@xmlns:a")]
    pub xmlns_a: String,
    #[serde(rename = "@xmlns:r")]
    pub xmlns_r: String,
    #[serde(rename = "c:chart")]
    pub chart: ChartXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ChartXml {
    #[serde(rename = "c:title", skip_serializing_if = "Option::is_none")]
    pub title: Option<TitleXml>,
    #[serde(rename = "c:plotArea")]
    pub plot_area: PlotAreaXml,
    #[serde(rename = "c:legend", skip_serializing_if = "Option::is_none")]
    pub legend: Option<LegendXml>,
    #[serde(rename = "c:plotVisOnly")]
    pub plot_vis_only: ValXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TitleXml {
    #[serde(rename = "c:tx")]
    pub tx: TxXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TxXml {
    #[serde(rename = "c:rich")]
    pub rich: RichXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct RichXml {
    #[serde(rename = "a:bodyPr")]
    pub body_pr: EmptyXml,
    #[serde(rename = "a:lstStyle")]
    pub lst_style: EmptyXml,
    #[serde(rename = "a:p")]
    pub p: PXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct PXml {
    #[serde(rename = "a:pPr")]
    pub p_pr: PPrXml,
    #[serde(rename = "a:r")]
    pub r: RXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct PPrXml {
    #[serde(rename = "a:defRPr")]
    pub def_r_pr: EmptyXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct RXml {
    #[serde(rename = "a:rPr", skip_serializing_if = "Option::is_none")]
    pub r_pr: Option<RPrXml>,
    #[serde(rename = "a:t")]
    pub t: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct RPrXml {
    #[serde(rename = "@lang")]
    pub lang: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct PlotAreaXml {
    #[serde(rename = "c:layout")]
    pub layout: EmptyXml,
    #[serde(rename = "c:barChart", skip_serializing_if = "Option::is_none")]
    pub bar_chart: Option<BarChartXml>,
    #[serde(rename = "c:lineChart", skip_serializing_if = "Option::is_none")]
    pub line_chart: Option<LineChartXml>,
    #[serde(rename = "c:catAx")]
    pub cat_ax: AxXml,
    #[serde(rename = "c:valAx")]
    pub val_ax: AxXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct BarChartXml {
    #[serde(rename = "c:barDir")]
    pub bar_dir: ValXml,
    #[serde(rename = "c:grouping")]
    pub grouping: ValXml,
    #[serde(rename = "c:ser")]
    pub ser: Vec<SerXml>,
    #[serde(rename = "c:axId")]
    pub ax_id: Vec<ValXml>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct LineChartXml {
    #[serde(rename = "c:grouping")]
    pub grouping: ValXml,
    #[serde(rename = "c:ser")]
    pub ser: Vec<SerXml>,
    #[serde(rename = "c:marker")]
    pub marker: MarkerXml,
    #[serde(rename = "c:axId")]
    pub ax_id: Vec<ValXml>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct MarkerXml {
    #[serde(rename = "c:symbol")]
    pub symbol: ValXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct SerXml {
    #[serde(rename = "c:idx")]
    pub idx: ValXml,
    #[serde(rename = "c:order")]
    pub order: ValXml,
    #[serde(rename = "c:tx", skip_serializing_if = "Option::is_none")]
    pub tx: Option<SerTxXml>,
    #[serde(rename = "c:cat")]
    pub cat: CatXml,
    #[serde(rename = "c:val")]
    pub val: CatXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct SerTxXml {
    #[serde(rename = "c:v")]
    pub v: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct StrRefXml {
    #[serde(rename = "c:f")]
    pub f: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct CatXml {
    #[serde(rename = "c:numRef", skip_serializing_if = "Option::is_none")]
    pub num_ref: Option<StrRefXml>,
    #[serde(rename = "c:strRef", skip_serializing_if = "Option::is_none")]
    pub str_ref: Option<StrRefXml>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct AxXml {
    #[serde(rename = "c:axId")]
    pub ax_id: ValXml,
    #[serde(rename = "c:scaling")]
    pub scaling: ScalingXml,
    #[serde(rename = "c:delete")]
    pub delete: ValXml,
    #[serde(rename = "c:axPos")]
    pub ax_pos: ValXml,
    #[serde(rename = "c:crossAx")]
    pub cross_ax: ValXml,
    #[serde(rename = "c:tickLblPos")]
    pub tick_lbl_pos: ValXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ScalingXml {
    #[serde(rename = "c:orientation")]
    pub orientation: OrientationXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct OrientationXml {
    #[serde(rename = "c:minMax")]
    pub min_max: ValXml,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ValXml {
    #[serde(rename = "@val")]
    pub val: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct LegendXml {
    #[serde(rename = "c:legendPos")]
    pub legend_pos: ValXml,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct EmptyXml {}
