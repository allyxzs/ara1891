use crate::nucleo::Summary;

pub fn chart_svg(s: &Summary) -> String {
    let mx = s.items.iter().map(|x| x.metric).fold(1.0_f64, f64::max);
    let mut out = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 360\">\
         <rect width=\"760\" height=\"360\" fill=\"#0d1424\"/>\
         <text x=\"24\" y=\"40\" fill=\"#ffffff\" font-size=\"23\" font-weight=\"bold\">ARA 1891 · distance km each way</text>");
    for (i, x) in s.items.iter().enumerate() {
        let y = 70 + i * 64;
        let w = 500.0 * x.metric / mx;
        out += &format!(
            "<text x=\"24\" y=\"{}\" fill=\"#e8eef7\" font-size=\"17\">{}</text>\
             <rect x=\"24\" y=\"{}\" width=\"{:.2}\" height=\"20\" rx=\"9\" fill=\"#4ade80\"/>\
             <text x=\"{:.2}\" y=\"{}\" fill=\"#38bdf8\" font-size=\"16\">{:.0} km</text>",
            y + 22, x.name, y + 30, w, 34.0 + w, y + 46, x.metric);
    }
    out + "</svg>\n"
}
