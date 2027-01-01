/// `matrix` is SVG `[a, b, c, d, e, f]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    pub d: &'static str,
    pub opacity: f32,
    pub matrix: [f32; 6],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconData {
    pub view_box: [f32; 2],
    pub layers: &'static [Layer],
}

include!(concat!(env!("OUT_DIR"), "/icons.rs"));
