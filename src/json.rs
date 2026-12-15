
//! JSON mínimo (parser + escape) só com stdlib — o suficiente para ler o
//! arquivo da grade e responder a API sem crates externas.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(m) => m.get(chave),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&Vec<Valor>> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

struct Parser<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while matches!(self.chars.peek(), Some(c) if c.is_whitespace()) {
            self.chars.next();
        }
    }
    fn espera(&mut self, esperado: char) -> Result<(), String> {
        self.espacos();
        match self.chars.next() {
            Some(c) if c == esperado => Ok(()),
            outro => Err(format!("esperado '{esperado}', veio {outro:?}")),
        }
    }
    fn literal(&mut self, palavra: &str, valor: Valor) -> Result<Valor, String> {
        for esperado in palavra.chars() {
            if self.chars.next() != Some(esperado) {
                return Err(format!("literal inválido, esperado {palavra}"));
            }
        }
        Ok(valor)
    }
    fn texto(&mut self) -> Result<String, String> {
        self.espera('"')?;
        let mut s = String::new();
        loop {
            match self.chars.next() {
                None => return Err("texto não fechado".into()),
                Some('"') => return Ok(s),
                Some('\\') => match self.chars.next() {
                    Some('n') => s.push('\n'),
                    Some('t') => s.push('\t'),
                    Some('r') => s.push('\r'),
                    Some('"') => s.push('"'),
                    Some('\\') => s.push('\\'),
                    Some('/') => s.push('/'),
                    Some('u') => {
                        let hex: String = self.chars.by_ref().take(4).collect();
                        let codigo = u32::from_str_radix(&hex, 16)
                            .map_err(|_| "escape \\u inválido".to_string())?;
                        s.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                    }
                    outro => return Err(format!("escape inválido: {outro:?}")),
                },
                Some(c) => s.push(c),
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let mut s = String::new();
        while matches!(self.chars.peek(), Some(c) if c.is_ascii_digit() || "-+.eE".contains(*c)) {
            s.push(self.chars.next().unwrap());
        }
        s.parse::<f64>()
            .map(Valor::Num)
            .map_err(|_| format!("número inválido: {s}"))
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.chars.peek() {
            Some('{') => {
                self.chars.next();
                let mut mapa = BTreeMap::new();
                self.espacos();
                if self.chars.peek() == Some(&'}') {
                    self.chars.next();
                    return Ok(Valor::Objeto(mapa));
                }
                loop {
                    self.espacos();
                    let chave = self.texto()?;
                    self.espera(':')?;
                    let v = self.valor()?;
                    mapa.insert(chave, v);
                    self.espacos();
                    match self.chars.next() {
                        Some(',') => continue,
                        Some('}') => break,
                        outro => return Err(format!("esperado ',' ou '}}', veio {outro:?}")),
                    }
                }
                Ok(Valor::Objeto(mapa))
            }
            Some('[') => {
                self.chars.next();
                let mut lista = Vec::new();
                self.espacos();
                if self.chars.peek() == Some(&']') {
                    self.chars.next();
                    return Ok(Valor::Lista(lista));
                }
                loop {
                    lista.push(self.valor()?);
                    self.espacos();
                    match self.chars.next() {
                        Some(',') => continue,
                        Some(']') => break,
                        outro => return Err(format!("esperado ',' ou ']', veio {outro:?}")),
                    }
                }
                Ok(Valor::Lista(lista))
            }
            Some('"') => Ok(Valor::Texto(self.texto()?)),
            Some('t') => self.literal("true", Valor::Bool(true)),
            Some('f') => self.literal("false", Valor::Bool(false)),
            Some('n') => self.literal("null", Valor::Nulo),
            Some(_) => self.numero(),
            None => Err("fim inesperado do JSON".into()),
        }
    }
}

pub fn analisar_json(entrada: &str) -> Result<Valor, String> {
    let mut p = Parser { chars: entrada.chars().peekable() };
    let v = p.valor()?;
    p.espacos();
    if p.chars.next().is_some() {
        return Err("conteúdo extra depois do JSON".into());
    }
    Ok(v)
}
