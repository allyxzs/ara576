
//! Gráfico SVG determinístico: audiência registrada por programa (demo).
use crate::exemplo::grade_demo;
use crate::nucleo::milhar;

pub fn grafico_svg() -> String {
    let programas = grade_demo();
    let maximo = programas.iter().map(|p| p.audiencia).fold(1.0f64, f64::max);
    let altura = 100 + programas.len() * 46;
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"800\" height=\"{altura}\" viewBox=\"0 0 800 {altura}\">"
    );
    s += &format!("<rect width=\"800\" height=\"{altura}\" fill=\"#f6efdd\"/>");
    s += "<text x=\"24\" y=\"38\" font-family=\"sans-serif\" font-size=\"19\" font-weight=\"bold\" fill=\"#33302a\">ARA 576 · Audiência registrada por programa (demo)</text>";
    s += "<text x=\"24\" y=\"60\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#7a6f57\">Números anotados pela emissora fictícia — o agente não mede audiência.</text>";
    for (i, p) in programas.iter().enumerate() {
        let y = 88 + i * 46;
        let larg = (p.audiencia / maximo * 380.0).round() as i64;
        let cor = if p.producao == "pendente" { "#c98a2d" } else { "#a33327" };
        s += &format!(
            "<text x=\"24\" y=\"{y}\" font-family=\"sans-serif\" font-size=\"13\" fill=\"#33302a\">{} {} {}–{} {}</text>",
            p.dia, p.inicio, p.fim, "", p.nome
        );
        s += &format!("<rect x=\"24\" y=\"{}\" width=\"{larg}\" height=\"15\" fill=\"{cor}\"/>", y + 6);
        s += &format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#33302a\">{} · {}</text>",
            32 + larg,
            y + 18,
            milhar(p.audiencia),
            p.producao
        );
    }
    s += "</svg>\n";
    s
}
