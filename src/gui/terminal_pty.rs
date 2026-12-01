//! Aba "Terminal da RRS": interpretador próprio (`shell_rrs`). Não abre PowerShell, cmd nem o
//! terminal do Windows, e nenhum processo dele mostra janela de console.
//! Aba "Ferramentas": Rust e Git portáteis da RRS.
//!
//! Regra de segurança: nenhum texto de catálogo, GitHub, IA ou rede é escrito no terminal.
//! Só o que o usuário digita e os atalhos fixos desta tela chegam ao interpretador.

use super::{draw_pill, BgEvent, StoreGui};
use crate::ferramentas::{self, Ferramenta};
use crate::shell_rrs::{Shell, Tipo};
use crate::terminal_studio;
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke};
use std::sync::Arc;

#[derive(Clone, Copy)]
enum Acao {
    InstalarRust,
    AtualizarRust,
    InstalarGit,
}

impl StoreGui {
    /// Aba 3: terminal próprio da RRS.
    pub(super) fn render_terminal_completo(&mut self, ui: &mut egui::Ui) {
        let mut sh = self.shell_rrs.take().unwrap_or_else(|| Shell::new(self.terminal_working_dir.clone()));
        sh.atualizar();
        if sh.rodando() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        }
        let p = self.palette();

        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(self.tr("🖥 Terminal da RRS")).strong().color(Color32::WHITE));
            draw_pill(ui, &format!("📁 {}", sh.cwd.display()), Color32::from_rgb(45, 55, 80));
            if sh.rodando() {
                if ui.button(self.tr("⛔ Parar")).clicked() {
                    sh.parar();
                }
                if ui
                    .small_button(self.tr("Fim da entrada"))
                    .on_hover_text(self.tr("Avisa ao programa que não vai chegar mais texto (como Ctrl+Z no Windows)"))
                    .clicked()
                {
                    sh.fechar_entrada();
                }
            }
            if ui.button(self.tr("🧹 Limpar")).clicked() {
                sh.limpar();
            }
            if ui.button(self.tr("🧰 Ferramentas")).clicked() {
                self.terminal_active_tab = 4;
            }
        });
        ui.label(
            RichText::new(self.tr(
                "Terminal próprio da RRS: não usa PowerShell nem cmd. Comandos básicos (cd, ls, cat, mkdir, cp, mv) são da RRS; cargo, git e rustc rodam direto. Digite ajuda.",
            ))
            .size(12.0)
            .color(p.text_secondary),
        );
        ui.add_space(4.0);

        // Atalhos fixos (nunca texto vindo de fora).
        ui.horizontal_wrapped(|ui| {
            let atalhos = [
                "cargo check",
                "cargo build",
                "cargo run",
                "cargo test",
                "cargo clippy",
                "cargo fmt",
                "git status",
                "ls",
                "ajuda",
            ];
            for cmd in atalhos {
                let botao = egui::Button::new(RichText::new(cmd).monospace().size(11.5));
                if ui.add_enabled(!sh.rodando(), botao).clicked() {
                    sh.executar(cmd);
                }
            }
        });
        ui.add_space(4.0);

        let altura = (ui.available_height() - 44.0).max(160.0);
        egui::Frame::NONE
            .fill(Color32::from_rgb(12, 14, 20))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 48, 70)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                let linha_h = ui.text_style_height(&egui::TextStyle::Monospace);
                egui::ScrollArea::both()
                    .id_salt("saida_terminal_rrs")
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .max_height(altura)
                    .show_rows(ui, linha_h, sh.linhas.len(), |ui, faixa| {
                        for l in sh.linhas.range(faixa) {
                            let cor = match l.tipo {
                                Tipo::Comando => Color32::from_rgb(120, 200, 255),
                                Tipo::Saida => Color32::from_rgb(215, 220, 230),
                                Tipo::Erro => Color32::from_rgb(240, 125, 110),
                                Tipo::Info => Color32::from_rgb(150, 165, 190),
                            };
                            ui.add(egui::Label::new(RichText::new(&l.texto).monospace().color(cor)).extend());
                        }
                    });
            });

        // Linha de comando: Enter roda, setas = histórico, Tab completa. Com programa rodando, vira entrada dele.
        let id = egui::Id::new("entrada_terminal_rrs");
        let tinha_foco = ui.memory(|m| m.has_focus(id));
        let mut novo_texto = None;
        if tinha_foco && !sh.rodando() {
            let (cima, baixo, tab) = ui.input_mut(|i| {
                (
                    i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                    i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                    i.consume_key(egui::Modifiers::NONE, egui::Key::Tab),
                )
            });
            let n = sh.historico.len();
            if cima && n > 0 {
                let i = self.shell_hist_idx.map(|i| i.saturating_sub(1)).unwrap_or(n - 1);
                self.shell_hist_idx = Some(i);
                novo_texto = Some(sh.historico[i].clone());
            }
            if baixo {
                match self.shell_hist_idx {
                    Some(i) if i + 1 < n => {
                        self.shell_hist_idx = Some(i + 1);
                        novo_texto = Some(sh.historico[i + 1].clone());
                    }
                    _ => {
                        self.shell_hist_idx = None;
                        novo_texto = Some(String::new());
                    }
                }
            }
            if tab {
                novo_texto = sh.completar(&self.shell_entrada);
            }
        }
        if let Some(t) = novo_texto {
            self.shell_entrada = t;
            let mut st = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
            let fim = egui::text::CCursor::new(self.shell_entrada.chars().count());
            st.cursor.set_char_range(Some(egui::text::CCursorRange::one(fim)));
            st.store(ui.ctx(), id);
        }

        let mut enviar = false;
        ui.horizontal(|ui| {
            let prompt = match sh.programa() {
                Some(prog) => format!("{prog} ⟵"),
                None => format!("RRS {}>", sh.cwd.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()),
            };
            ui.label(RichText::new(prompt).monospace().strong().color(Color32::from_rgb(120, 200, 255)));
            let dica = if sh.rodando() {
                self.tr("texto para o programa que está rodando (Enter envia)")
            } else {
                self.tr("digite um comando e Enter (ajuda mostra a lista)")
            };
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.shell_entrada)
                    .id(id)
                    .font(egui::TextStyle::Monospace)
                    .hint_text(dica)
                    .lock_focus(true)
                    .desired_width(f32::INFINITY),
            );
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                enviar = true;
                resp.request_focus();
            }
        });
        if enviar {
            let linha = std::mem::take(&mut self.shell_entrada);
            self.shell_hist_idx = None;
            if sh.rodando() {
                sh.enviar_entrada(&linha);
            } else {
                sh.executar(&linha);
            }
        }
        if sh.cwd != self.terminal_working_dir {
            self.terminal_working_dir = sh.cwd.clone();
            self.terminal_dir_input = sh.cwd.to_string_lossy().to_string();
        }
        self.shell_rrs = Some(sh);
    }

    pub(super) fn spawn_ferramentas_situacao(&mut self) {
        if self.ferramentas_conferindo {
            return;
        }
        self.ferramentas_conferindo = true;
        let events = Arc::clone(&self.bg_events);
        std::thread::spawn(move || {
            let s = ferramentas::situacao();
            events.lock().unwrap().push(BgEvent::FerramentasSituacao(s));
        });
    }

    fn spawn_ferramenta(&mut self, acao: Acao) {
        if self.ferramentas_ocupado {
            return;
        }
        self.ferramentas_ocupado = true;
        self.ferramentas_msg = self.tr("⏳ Começando...");
        let events = Arc::clone(&self.bg_events);
        self.rt.spawn(async move {
            let ev = Arc::clone(&events);
            let avisar = move |m: String| ev.lock().unwrap().push(BgEvent::FerramentasProgresso(m));
            let r = match acao {
                Acao::InstalarRust => ferramentas::instalar_rust(&avisar).await,
                Acao::AtualizarRust => ferramentas::atualizar_rust(&avisar).await,
                Acao::InstalarGit => ferramentas::instalar_git(&avisar).await,
            };
            events.lock().unwrap().push(BgEvent::FerramentasFim(r.map_err(|e| format!("{e:#}"))));
        });
    }

    fn spawn_remover_ferramenta(&mut self, f: Ferramenta) {
        if self.ferramentas_ocupado {
            return;
        }
        self.ferramentas_ocupado = true;
        self.ferramentas_msg = self.tr("⏳ Removendo...");
        let feito = match f {
            Ferramenta::Rust => self.tr("Rust portátil removido"),
            Ferramenta::Git => self.tr("Git portátil removido"),
        };
        let events = Arc::clone(&self.bg_events);
        std::thread::spawn(move || {
            let r = ferramentas::remover(f).map(|_| feito).map_err(|e| format!("{e:#}"));
            events.lock().unwrap().push(BgEvent::FerramentasFim(r));
        });
    }

    /// Aba 4: Rust e Git portáteis (instalar, atualizar, remover).
    pub(super) fn render_ferramentas(&mut self, ui: &mut egui::Ui) {
        if self.ferramentas_info.is_none() {
            self.spawn_ferramentas_situacao();
        }
        if self.ferramentas_ocupado {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
        }
        let p = self.palette();

        ui.label(RichText::new(self.tr("🧰 Ferramentas portáteis da RRS")).size(16.0).strong().color(Color32::WHITE));
        ui.label(
            RichText::new(self.tr(
                "Baixadas uma vez para a pasta abaixo, conferidas por SHA-256 e sem mexer no PATH do Windows. O terminal completo, os atalhos do console e o avaliador da RRS passam a usar estas versões.",
            ))
            .size(12.0)
            .color(p.text_secondary),
        );
        ui.add_space(6.0);

        let Some(info) = self.ferramentas_info.clone() else {
            ui.label(RichText::new(self.tr("⏳ Conferindo as ferramentas...")).color(Color32::GRAY));
            return;
        };

        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(self.tr("Pasta:")).strong());
            ui.monospace(info.pasta.display().to_string());
            ui.label(format!("({} MB)", info.tamanho_mb));
            if ui.button(self.tr("📁 Abrir Explorer")).clicked() {
                let _ = std::fs::create_dir_all(&info.pasta);
                if let Err(e) = terminal_studio::open_in_explorer(&info.pasta) {
                    self.status_msg = e;
                    self.status_is_error = true;
                }
            }
            if ui.button(self.tr("🔄 Atualizar")).clicked() {
                self.spawn_ferramentas_situacao();
            }
        });
        ui.add_space(8.0);

        let ocupado = self.ferramentas_ocupado;
        let mut acao = None;
        let mut remover = None;

        // ─── RUST ───
        self.cartao_ferramenta(ui, |gui, ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("🦀 Rust (stable, GNU)").strong().size(14.0).color(Color32::WHITE));
                match &info.rust {
                    Some(v) => draw_pill(ui, v, Color32::from_rgb(30, 110, 60)),
                    None => draw_pill(ui, &gui.tr("não instalado"), Color32::from_rgb(90, 60, 40)),
                }
                if info.clippy {
                    draw_pill(ui, "clippy: ✔", Color32::from_rgb(40, 100, 70));
                }
                if info.rustfmt {
                    draw_pill(ui, "rustfmt: ✔", Color32::from_rgb(40, 100, 70));
                }
            });
            ui.label(
                RichText::new(gui.tr(
                    "cargo, rustc, rustup, clippy e rustfmt (cerca de 1 GB). Não precisa de Visual Studio. Crates que compilam código C no build.rs precisam de gcc, que não vem junto.",
                ))
                .size(11.5)
                .color(Color32::from_rgb(150, 165, 190)),
            );
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!ocupado, |ui| {
                    if info.rust.is_none() {
                        if ui.button(gui.tr("⬇ Instalar Rust")).clicked() {
                            acao = Some(Acao::InstalarRust);
                        }
                    } else {
                        if ui.button(gui.tr("🔄 Atualizar Rust")).clicked() {
                            acao = Some(Acao::AtualizarRust);
                        }
                        if ui.button(gui.tr("🗑 Remover")).clicked() {
                            remover = Some(Ferramenta::Rust);
                        }
                    }
                });
            });
        });

        // ─── GIT ───
        self.cartao_ferramenta(ui, |gui, ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Git (MinGit)").strong().size(14.0).color(Color32::WHITE));
                match &info.git {
                    Some(v) => draw_pill(ui, v, Color32::from_rgb(30, 110, 60)),
                    None => draw_pill(ui, &gui.tr("não instalado"), Color32::from_rgb(90, 60, 40)),
                }
            });
            ui.label(
                RichText::new(gui.tr(
                    "Versão mínima oficial do Git for Windows (cerca de 90 MB), baixada da última release no GitHub.",
                ))
                .size(11.5)
                .color(Color32::from_rgb(150, 165, 190)),
            );
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!ocupado, |ui| {
                    if info.git.is_none() {
                        if ui.button(gui.tr("⬇ Instalar Git")).clicked() {
                            acao = Some(Acao::InstalarGit);
                        }
                    } else {
                        if ui.button(gui.tr("🔄 Atualizar Git")).clicked() {
                            acao = Some(Acao::InstalarGit);
                        }
                        if ui.button(gui.tr("🗑 Remover")).clicked() {
                            remover = Some(Ferramenta::Git);
                        }
                    }
                });
            });
        });

        if let Some(a) = acao {
            self.spawn_ferramenta(a);
        }
        if remover.is_some() {
            self.ferramentas_remover = remover;
        }

        if let Some(f) = self.ferramentas_remover {
            ui.add_space(6.0);
            let nome = match f {
                Ferramenta::Rust => "Rust",
                Ferramenta::Git => "Git",
            };
            ui.colored_label(
                Color32::from_rgb(240, 180, 80),
                format!("⚠ {} {nome}?", self.tr("Remover da pasta da RRS (dá para baixar de novo depois):")),
            );
            ui.horizontal(|ui| {
                if ui.button(self.tr("Confirmar remoção")).clicked() {
                    self.ferramentas_remover = None;
                    self.spawn_remover_ferramenta(f);
                }
                if ui.button(self.tr("Cancelar")).clicked() {
                    self.ferramentas_remover = None;
                }
            });
        }

        if !self.ferramentas_msg.is_empty() {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if self.ferramentas_ocupado {
                    ui.spinner();
                }
                ui.label(RichText::new(&self.ferramentas_msg).color(p.text_secondary));
            });
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(self.tr("Depois de instalar, feche o terminal completo (exit) e abra um novo para ele enxergar as ferramentas."))
                .size(11.5)
                .color(Color32::GRAY),
        );
    }

    fn cartao_ferramenta(&mut self, ui: &mut egui::Ui, conteudo: impl FnOnce(&mut Self, &mut egui::Ui)) {
        egui::Frame::NONE
            .fill(Color32::from_rgb(18, 24, 34))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 48, 70)))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                conteudo(self, ui);
            });
        ui.add_space(6.0);
    }
}
