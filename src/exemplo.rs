
//! Demonstração determinística: emissora fictícia, referência 2026-12-15.
//! O conflito da segunda é proposital: mostra a trava funcionando.
use crate::nucleo::{analisar, formatar, Programa, Resumo};

fn p(nome: &str, dia: &str, inicio: &str, fim: &str, tipo: &str, audiencia: f64, producao: &str) -> Programa {
    Programa {
        nome: nome.into(),
        dia: dia.into(),
        inicio: inicio.into(),
        fim: fim.into(),
        tipo: tipo.into(),
        audiencia,
        producao: producao.into(),
    }
}

pub fn grade_demo() -> Vec<Programa> {
    vec![
        p("Jornal da Manhã", "seg", "06:00", "08:00", "jornalismo", 42000.0, "pronto"),
        p("Manhã Musical", "seg", "08:00", "11:00", "musical", 35500.0, "pronto"),
        p("Esporte Total", "seg", "11:00", "12:30", "esporte", 28900.0, "pendente"),
        p("Plantão Extra", "seg", "11:30", "12:00", "jornalismo", 31200.0, "gravando"),
        p("Tarde Sertaneja", "seg", "12:30", "15:00", "musical", 24100.0, "pronto"),
        p("Jornal da Noite", "seg", "18:00", "19:00", "jornalismo", 51300.0, "gravando"),
        p("Cinema em Casa", "ter", "20:00", "22:00", "entretenimento", 47800.0, "pendente"),
    ]
}

pub fn resumo_demo() -> Resumo {
    analisar("Rádio Vale FM (fictícia)", grade_demo()).expect("demo válida")
}

pub fn rodar_demo() -> String {
    formatar(&resumo_demo()) + "\n(dados fictícios de demonstração; referência 2026-12-15)"
}
