
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use ara576::exemplo::{resumo_demo, rodar_demo};
use ara576::grafico::grafico_svg;
use ara576::json::analisar_json;
use ara576::nucleo::{analisar, minutos, programas_de_json, Programa};
use ara576::web::atender;

#[test]
fn demo_conferida() {
    let r = resumo_demo();
    assert_eq!(r.total, 7);
    assert_eq!(r.prontos, 3);
    assert_eq!(r.gravando, 2);
    assert_eq!(r.pendentes.len(), 2);
    // conflito proposital: Plantão Extra dentro do Esporte Total (seg)
    assert_eq!(r.conflitos.len(), 1);
    assert!(r.conflitos[0].contains("Plantão Extra"));
    assert_eq!(r.maior_audiencia.as_ref().unwrap().nome, "Jornal da Noite");
}

#[test]
fn grade_sem_conflito_e_encostada_nao_conflita() {
    let mk = |nome: &str, ini: &str, fim: &str| Programa {
        nome: nome.into(), dia: "qua".into(), inicio: ini.into(), fim: fim.into(),
        tipo: "geral".into(), audiencia: 100.0, producao: "pronto".into(),
    };
    // um termina 08:00, o outro começa 08:00: encostado não é conflito
    let r = analisar("X", vec![mk("A", "06:00", "08:00"), mk("B", "08:00", "09:00")]).unwrap();
    assert!(r.conflitos.is_empty());
    assert_eq!(r.horas_grade, 3.0);
}

#[test]
fn validacao() {
    assert_eq!(minutos("06:30").unwrap(), 390);
    assert!(minutos("25:00").is_err());
    let ruim = Programa {
        nome: "Invertido".into(), dia: "seg".into(), inicio: "10:00".into(),
        fim: "09:00".into(), tipo: "geral".into(), audiencia: 0.0, producao: "pronto".into(),
    };
    assert!(analisar("X", vec![ruim]).is_err());
}

#[test]
fn json_da_grade() {
    let v = analisar_json(
        r#"{"emissora":"Rádio Teste","programas":[{"nome":"Amanhecer","dia":"sex","inicio":"05:00","fim":"07:00","tipo":"musical","audiencia":12000,"producao":"pronto"}]}"#,
    )
    .unwrap();
    let (emissora, programas) = programas_de_json(&v).unwrap();
    assert_eq!(emissora, "Rádio Teste");
    assert_eq!(programas[0].duracao_min(), 120);
    assert!(analisar_json("{ops").is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(rodar_demo(), rodar_demo());
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("51.300"));
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(4) {
            if let Ok(s) = stream {
                atender(s);
            }
        }
    });
    let pedir = |requisicao: &str| -> String {
        let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
        s.write_all(requisicao.as_bytes()).unwrap();
        let mut resposta = String::new();
        s.read_to_string(&mut resposta).unwrap();
        resposta
    };
    let health = pedir("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(health.contains(r#"{"ok":true,"agente":"ara576","porta":5760}"#), "{health}");
    let demo = pedir("GET /api/demo HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(demo.contains("Plantão Extra"), "{demo}");
    let pagina = pedir("GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(pagina.contains("NO AR") && pagina.contains("grade de programação"));
    let corpo = r#"{"emissora":"X","programas":[]}"#;
    let post = pedir(&format!(
        "POST /api/analisar HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\n\r\n{corpo}",
        corpo.len()
    ));
    assert!(post.contains("200 OK") && post.contains(r#""total":0"#), "{post}");
}
