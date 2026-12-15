# ARA 576 — Rádio & TV

![Demonstração do ARA 576](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 576">

**A grade de programação em papel de jornal: horários, conflitos, audiência registrada e produção pendente.**

Família ARA 5xx (Agentes de Domínio). Local e privado: roda em `127.0.0.1:5760`, Rust só com biblioteca padrão (nenhuma crate externa — nem o parser JSON), sem CDN e sem mandar dado algum para fora da máquina. Audiência é a registrada pela emissora; o agente não mede nada.

## O que faz

- **Grade por horário** — programas ordenados por dia da semana e hora de início, com total de horas no ar.
- **Conflitos detectados** — sobreposição de horários no mesmo dia é apontada (programas encostados, um terminando quando o outro começa, não conflitam). Na demo o conflito é proposital.
- **Audiência registrada** — média ponderada pela duração e o programa de maior audiência.
- **Produção pendente** — status `pronto`/`gravando`/`pendente` por programa, com a lista do que falta produzir.
- **Interface-objeto: grade em papel de jornal** ao lado do estúdio, com letreiro **NO AR** e microfone de estúdio.
- **Interface web-objeto** própria (veja o print abaixo), sem esqueleto compartilhado com os outros ARA.
- **Gráfico SVG** gerado pelo próprio código (comando `grafico`), determinístico byte a byte — o `make check` confere com `diff`.

## Exemplo conferido (demo)

`./bin/ara576 demo` usa dados fictícios fixos e data de referência fixa (offline, determinística):

```text
ARA 576 · Rádio & TV — Rádio Vale FM (fictícia)
Grade: 7 programas · 12,5h no ar · produção: 3 prontos, 2 gravando, 2 pendentes
Audiência registrada: média ponderada 36.528 por programa
Maior audiência: 'Jornal da Noite' (seg 18:00–19:00) — 51.300
⚠ Conflitos de horário:
  seg: 'Esporte Total' (11:00–12:30) × 'Plantão Extra' (11:30–12:00)
Produção pendente:
  seg 11:00–12:30 Esporte Total
  ter 20:00–22:00 Cinema em Casa
Grade:
  seg 06:00–08:00 Jornal da Manhã (jornalismo) · audiência 42.000 · pronto
  seg 08:00–11:00 Manhã Musical (musical) · audiência 35.500 · pronto
  seg 11:00–12:30 Esporte Total (esporte) · audiência 28.900 · pendente
  seg 11:30–12:00 Plantão Extra (jornalismo) · audiência 31.200 · gravando
  seg 12:30–15:00 Tarde Sertaneja (musical) · audiência 24.100 · pronto
  seg 18:00–19:00 Jornal da Noite (jornalismo) · audiência 51.300 · gravando
  ter 20:00–22:00 Cinema em Casa (entretenimento) · audiência 47.800 · pendente
(dados fictícios de demonstração; referência 2026-12-15)
```

![Interface do ARA 576](assets/print.png)

![Gráfico gerado pelo próprio ARA 576](assets/grafico.svg)

## Como rodar

```bash
./bin/ara576 demo                      # demonstração determinística offline
./bin/ara576 analisar exemplo/grade.json # sua grade em JSON
./bin/ara576 grafico assets/grafico.svg  # regenera o gráfico
./bin/ara576 serve                     # http://127.0.0.1:5760
./bin/ara576 --version
```

Formato do arquivo ([`exemplo/grade.json`](exemplo/grade.json)): `emissora` e `programas[]` com `nome`, `dia` (`seg`–`dom`), `inicio`/`fim` (`HH:MM`), `tipo`, `audiencia` e `producao` (`pronto`, `gravando` ou `pendente`). Requer Rust/cargo (o lançador compila o release na primeira chamada).

## Interface web e API JSON

O servidor escuta **só** em `127.0.0.1:5760` (nada sai da máquina, sem CDN, sem telemetria):

- `GET /` — a interface-objeto.
- `GET /api/health` → `{"ok":true,"agente":"ara576","porta":5760}`
- `GET /api/demo` — o resumo da demonstração em JSON.
- `POST /api/analisar` — corpo JSON no formato do exemplo; devolve o resumo (400 se inválido).

## Testes

```bash
make check   # testes + demo + gráfico conferido byte a byte
```

Testes de integração (`cargo test`) cobrem a demo (incluindo o conflito proposital), grade encostada sem conflito, validação de horários, o parser JSON, determinismo e o servidor (health/demo/POST/página).

## Privacidade

Local e privado, no padrão da família ARA 5xx: só biblioteca padrão da linguagem, zero dependências, nenhuma chamada de rede externa, nenhum dado enviado para nuvem. Os números são os que você registra no arquivo JSON ou envia para a API local — o agente calcula e organiza, não inventa audiência, receita nem resultado.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
