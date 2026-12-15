
//! Servidor local (só 127.0.0.1) + interface-objeto: grade de programação
//! em papel de jornal com microfone de estúdio e letreiro NO AR.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::resumo_demo;
use crate::json::analisar_json;
use crate::nucleo::{analisar, programas_de_json, resumo_json};

pub const PORTA: u16 = 5760;

pub const PAGINA: &str = r#"<!doctype html><html lang="pt-BR"><head><meta charset="utf-8">
<title>ARA 576 · Rádio &amp; TV</title><style>
body{margin:0;background:#3d3830;font-family:Georgia,serif;color:#33302a}
main{max-width:1020px;margin:26px auto;padding:0 16px;display:grid;grid-template-columns:1.7fr 1fr;gap:20px}
.jornal{background:#f6efdd;padding:24px 30px;box-shadow:0 12px 28px rgba(0,0,0,.45)}
.jornal h1{text-align:center;font-size:30px;margin:0;border-bottom:4px double #33302a;padding-bottom:10px}
.jornal .sub{text-align:center;letter-spacing:3px;font-size:12px;text-transform:uppercase;color:#7a6f57;margin:8px 0 16px}
table{width:100%;border-collapse:collapse;font-size:15px}
th{text-align:left;border-bottom:2px solid #33302a;padding:6px 8px}
td{border-bottom:1px solid #ddd0ae;padding:7px 8px}
.pendente{color:#a36a12;font-weight:bold}.conflito{background:#f3d9d4}
button{background:#a33327;color:#f6efdd;border:0;border-radius:6px;padding:12px 20px;font-size:16px;font-weight:bold;cursor:pointer;margin-top:16px;font-family:inherit}
.estudio{background:#23201c;border-radius:14px;padding:22px;text-align:center;color:#f6efdd;box-shadow:0 14px 30px rgba(0,0,0,.55)}
.noar{display:inline-block;background:#a33327;color:#fff;font-weight:bold;letter-spacing:3px;padding:6px 18px;border-radius:4px;animation:pulsa 1.6s infinite}
@keyframes pulsa{50%{opacity:.45}}
.mic{font-size:84px;line-height:1.2}
.estudio p{line-height:1.6;font-size:15px}small{color:#8a7d63}
@media(max-width:840px){main{grid-template-columns:1fr}}
</style></head><body><main>
<section class="jornal"><h1>ARA 576 — Rádio &amp; TV</h1>
<p class="sub">grade de programação · audiência · produção</p>
<div id="grade"><p>A grade da demo aparece aqui ao ligar o transmissor.</p></div>
<button id="ligar">📻 Ligar o transmissor (demo)</button>
<p><small>Local e privado (127.0.0.1:5760). Audiência é a registrada pela emissora — o agente não mede nada.</small></p>
</section>
<aside class="estudio"><span class="noar">● NO AR</span><div class="mic">🎙️</div>
<p id="resumo">Microfone de estúdio pronto. Ligue o transmissor para ver conflitos, audiência média e produção pendente.</p></aside>
</main><script>
document.getElementById("ligar").onclick=async()=>{
 const r=await (await fetch("/api/demo")).json();
 grade.innerHTML="<table><tr><th>Dia</th><th>Horário</th><th>Programa</th><th>Audiência</th><th>Produção</th></tr>"+
  r.programas.map(p=>"<tr><td>"+p.dia+"</td><td>"+p.inicio+"–"+p.fim+"</td><td>"+p.nome+" <small>("+p.tipo+")</small></td><td>"+p.audiencia.toLocaleString("pt-BR")+"</td><td class='"+(p.producao==="pendente"?"pendente":"")+"'>"+p.producao+"</td></tr>").join("")+"</table>"+
  (r.conflitos.length?"<p class='conflito' style='padding:10px'>⚠ Conflito: "+r.conflitos.join("; ")+"</p>":"");
 resumo.innerHTML="<b>"+r.emissora+"</b><br>"+r.total+" programas · "+String(r.horas_grade).replace(".",",")+"h de grade<br>"+
  "Audiência média ponderada: <b>"+r.audiencia_media_ponderada.toLocaleString("pt-BR")+"</b><br>"+
  "Produção pendente: "+(r.pendentes.join("; ")||"nenhuma");
};
</script></body></html>"#;

fn responder(stream: &mut TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo {
        200 => "200 OK",
        400 => "400 Bad Request",
        _ => "404 Not Found",
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

pub fn atender(mut stream: TcpStream) {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 4096];
    // lê até o fim dos cabeçalhos e, se houver, o corpo pelo Content-Length
    let mut corpo_esperado: Option<usize> = None;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buffer.extend_from_slice(&pedaco[..n]);
                let texto = String::from_utf8_lossy(&buffer);
                if let Some(pos) = texto.find("\r\n\r\n") {
                    if corpo_esperado.is_none() {
                        corpo_esperado = texto[..pos]
                            .lines()
                            .find_map(|l| {
                                l.to_lowercase()
                                    .strip_prefix("content-length:")
                                    .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                            })
                            .or(Some(0));
                    }
                    if buffer.len() >= pos + 4 + corpo_esperado.unwrap_or(0) {
                        break;
                    }
                }
                if buffer.len() > 1_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buffer).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho = linha.next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara576\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &resumo_json(&resumo_demo()),
        ),
        ("POST", "/api/analisar") => {
            let resultado = analisar_json(corpo)
                .and_then(|v| programas_de_json(&v))
                .and_then(|(emissora, programas)| analisar(&emissora, programas));
            match resultado {
                Ok(r) => responder(&mut stream, 200, "application/json; charset=utf-8", &resumo_json(&r)),
                Err(e) => responder(
                    &mut stream,
                    400,
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":\"{}\"}}", crate::json::escapar(&e)),
                ),
            }
        }
        _ => responder(&mut stream, 404, "application/json; charset=utf-8", "{\"erro\":\"rota não encontrada\"}"),
    }
}

pub fn servir() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 576 · Rádio & TV em http://127.0.0.1:{PORTA} (só local)");
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || atender(s));
        }
    }
    Ok(())
}
