
//! Núcleo do ARA 576: grade por horário, conflitos de sobreposição no mesmo
//! dia, audiência REGISTRADA (ninguém mede nada aqui) e produção pendente.
use crate::json::{escapar, Valor};

#[derive(Debug, Clone, PartialEq)]
pub struct Programa {
    pub nome: String,
    pub dia: String,    // seg, ter, qua, qui, sex, sab, dom
    pub inicio: String, // HH:MM
    pub fim: String,    // HH:MM
    pub tipo: String,   // jornalismo, musical, esporte, entretenimento...
    pub audiencia: f64, // registrada pela emissora
    pub producao: String, // pronto, gravando, pendente
}

impl Programa {
    pub fn inicio_min(&self) -> i64 {
        minutos(&self.inicio).unwrap_or(0)
    }
    pub fn fim_min(&self) -> i64 {
        minutos(&self.fim).unwrap_or(0)
    }
    pub fn duracao_min(&self) -> i64 {
        self.fim_min() - self.inicio_min()
    }
}

pub fn minutos(hhmm: &str) -> Result<i64, String> {
    let (h, m) = hhmm
        .split_once(':')
        .ok_or_else(|| format!("horário inválido: {hhmm}"))?;
    let h: i64 = h.parse().map_err(|_| format!("horário inválido: {hhmm}"))?;
    let m: i64 = m.parse().map_err(|_| format!("horário inválido: {hhmm}"))?;
    if !(0..=23).contains(&h) || !(0..=59).contains(&m) {
        return Err(format!("horário fora do relógio: {hhmm}"));
    }
    Ok(h * 60 + m)
}

pub const DIAS: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sab", "dom"];

#[derive(Debug, Clone)]
pub struct Resumo {
    pub emissora: String,
    pub programas: Vec<Programa>,
    pub total: usize,
    pub horas_grade: f64,
    pub audiencia_media_ponderada: f64,
    pub maior_audiencia: Option<Programa>,
    pub conflitos: Vec<String>,
    pub pendentes: Vec<String>,
    pub gravando: usize,
    pub prontos: usize,
}

pub fn programas_de_json(v: &Valor) -> Result<(String, Vec<Programa>), String> {
    let emissora = v
        .get("emissora")
        .and_then(|x| x.texto())
        .unwrap_or("(sem nome)")
        .to_string();
    let lista = v
        .get("programas")
        .and_then(|x| x.lista())
        .ok_or("arquivo sem lista 'programas'")?;
    let mut programas = Vec::new();
    for item in lista {
        let campo = |nome: &str| -> Result<String, String> {
            item.get(nome)
                .and_then(|x| x.texto())
                .map(|s| s.to_string())
                .ok_or_else(|| format!("programa sem campo '{nome}'"))
        };
        programas.push(Programa {
            nome: campo("nome")?,
            dia: campo("dia")?,
            inicio: campo("inicio")?,
            fim: campo("fim")?,
            tipo: campo("tipo").unwrap_or_else(|_| "geral".into()),
            audiencia: item.get("audiencia").and_then(|x| x.numero()).unwrap_or(0.0),
            producao: campo("producao").unwrap_or_else(|_| "pendente".into()),
        });
    }
    Ok((emissora, programas))
}

pub fn analisar(emissora: &str, mut programas: Vec<Programa>) -> Result<Resumo, String> {
    for p in &programas {
        if !DIAS.contains(&p.dia.as_str()) {
            return Err(format!("dia inválido em '{}': {}", p.nome, p.dia));
        }
        minutos(&p.inicio)?;
        minutos(&p.fim)?;
        if p.duracao_min() <= 0 {
            return Err(format!("'{}' termina antes de começar ({}–{})", p.nome, p.inicio, p.fim));
        }
        if !["pronto", "gravando", "pendente"].contains(&p.producao.as_str()) {
            return Err(format!("produção inválida em '{}': {}", p.nome, p.producao));
        }
        if p.audiencia < 0.0 {
            return Err(format!("audiência negativa em '{}'", p.nome));
        }
    }
    programas.sort_by(|a, b| {
        let da = DIAS.iter().position(|d| *d == a.dia).unwrap_or(9);
        let db = DIAS.iter().position(|d| *d == b.dia).unwrap_or(9);
        da.cmp(&db)
            .then(a.inicio_min().cmp(&b.inicio_min()))
            .then(a.nome.cmp(&b.nome))
    });
    let mut conflitos = Vec::new();
    for i in 0..programas.len() {
        for j in (i + 1)..programas.len() {
            let (a, b) = (&programas[i], &programas[j]);
            if a.dia == b.dia && a.inicio_min() < b.fim_min() && b.inicio_min() < a.fim_min() {
                conflitos.push(format!(
                    "{}: '{}' ({}–{}) × '{}' ({}–{})",
                    a.dia, a.nome, a.inicio, a.fim, b.nome, b.inicio, b.fim
                ));
            }
        }
    }
    let minutos_total: i64 = programas.iter().map(|p| p.duracao_min()).sum();
    let audiencia_media_ponderada = if minutos_total > 0 {
        programas.iter().map(|p| p.audiencia * p.duracao_min() as f64).sum::<f64>()
            / minutos_total as f64
    } else {
        0.0
    };
    Ok(Resumo {
        emissora: emissora.to_string(),
        total: programas.len(),
        horas_grade: (minutos_total as f64 / 60.0 * 10.0).round() / 10.0,
        audiencia_media_ponderada: audiencia_media_ponderada.round(),
        maior_audiencia: programas
            .iter()
            .max_by(|a, b| a.audiencia.partial_cmp(&b.audiencia).unwrap())
            .cloned(),
        conflitos,
        pendentes: programas
            .iter()
            .filter(|p| p.producao == "pendente")
            .map(|p| format!("{} {}–{} {}", p.dia, p.inicio, p.fim, p.nome))
            .collect(),
        gravando: programas.iter().filter(|p| p.producao == "gravando").count(),
        prontos: programas.iter().filter(|p| p.producao == "pronto").count(),
        programas,
    })
}

pub fn milhar(v: f64) -> String {
    let n = v.round() as i64;
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

pub fn formatar(r: &Resumo) -> String {
    let mut l = vec![
        format!("ARA 576 · Rádio & TV — {}", r.emissora),
        format!(
            "Grade: {} programas · {}h no ar · produção: {} prontos, {} gravando, {} pendentes",
            r.total,
            format!("{:.1}", r.horas_grade).replace('.', ","),
            r.prontos,
            r.gravando,
            r.pendentes.len()
        ),
        format!(
            "Audiência registrada: média ponderada {} por programa",
            milhar(r.audiencia_media_ponderada)
        ),
    ];
    if let Some(m) = &r.maior_audiencia {
        l.push(format!(
            "Maior audiência: '{}' ({} {}–{}) — {}",
            m.nome, m.dia, m.inicio, m.fim, milhar(m.audiencia)
        ));
    }
    if r.conflitos.is_empty() {
        l.push("Conflitos de horário: nenhum ✓".into());
    } else {
        l.push("⚠ Conflitos de horário:".into());
        for c in &r.conflitos {
            l.push(format!("  {c}"));
        }
    }
    if !r.pendentes.is_empty() {
        l.push("Produção pendente:".into());
        for p in &r.pendentes {
            l.push(format!("  {p}"));
        }
    }
    l.push("Grade:".into());
    for p in &r.programas {
        l.push(format!(
            "  {} {}–{} {} ({}) · audiência {} · {}",
            p.dia, p.inicio, p.fim, p.nome, p.tipo, milhar(p.audiencia), p.producao
        ));
    }
    l.join("\n")
}

pub fn resumo_json(r: &Resumo) -> String {
    let programas: Vec<String> = r
        .programas
        .iter()
        .map(|p| {
            format!(
                "{{\"nome\":\"{}\",\"dia\":\"{}\",\"inicio\":\"{}\",\"fim\":\"{}\",\"tipo\":\"{}\",\"audiencia\":{},\"producao\":\"{}\"}}",
                escapar(&p.nome), p.dia, p.inicio, p.fim, escapar(&p.tipo), p.audiencia, p.producao
            )
        })
        .collect();
    let lista = |itens: &[String]| -> String {
        itens
            .iter()
            .map(|s| format!("\"{}\"", escapar(s)))
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "{{\"emissora\":\"{}\",\"total\":{},\"horas_grade\":{},\"audiencia_media_ponderada\":{},\"conflitos\":[{}],\"pendentes\":[{}],\"prontos\":{},\"gravando\":{},\"programas\":[{}]}}",
        escapar(&r.emissora),
        r.total,
        r.horas_grade,
        r.audiencia_media_ponderada,
        lista(&r.conflitos),
        lista(&r.pendentes),
        r.prontos,
        r.gravando,
        programas.join(",")
    )
}
