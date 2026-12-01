//! Tela "Estúdio Rust": editor com cores, conferência de sintaxe, arquivos do projeto,
//! projeto Cargo, dependências do crates.io e calculadora. Tudo dentro da RRS: não abre
//! terminal, não roda compilador e não chama outro programa (a lógica está em `crate::estudio`).

use super::{draw_pill, BgEvent, StoreGui};
use crate::brand;
use crate::estudio::{self, Entrada, ErroSintaxe, MODELOS};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Default)]
pub(super) struct EstadoEstudio {
    pasta: PathBuf,
    lista: Vec<Entrada>,
    raiz_projeto: Option<PathBuf>,
    deps: Vec<(String, String)>,
    arquivo: Option<PathBuf>,
    texto: String,
    salvo: String,
    salvar_como: String,
    selecionado: Option<PathBuf>,
    nome_novo: String,
    renomear_para: String,
    projeto_nome: String,
    projeto_lib: bool,
    dep_nome: String,
    dep_ocupado: bool,
    calc: String,
    calc_res: Option<Result<String, String>>,
    sintaxe: Option<Result<(), ErroSintaxe>>,
    sintaxe_de: u64,
    pendente_abrir: Option<PathBuf>,
    msg: String,
    msg_erro: bool,
    iniciado: bool,
}

fn hash(texto: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    texto.hash(&mut h);
    h.finish()
}

impl EstadoEstudio {
    fn sujo(&self) -> bool {
        self.texto != self.salvo
    }

    fn avisar(&mut self, msg: impl Into<String>, erro: bool) {
        self.msg = msg.into();
        self.msg_erro = erro;
    }

    /// Lê a pasta (só quando ela muda ou depois de uma ação; nunca a cada quadro).
    fn recarregar(&mut self) {
        match estudio::listar(&self.pasta) {
            Ok(l) => self.lista = l,
            Err(e) => {
                self.lista.clear();
                self.avisar(format!("{e:#}"), true);
            }
        }
        self.raiz_projeto = estudio::raiz_do_projeto(&self.pasta);
        self.deps = self
            .raiz_projeto
            .as_ref()
            .and_then(|r| std::fs::read_to_string(r.join("Cargo.toml")).ok())
            .map(|t| estudio::dependencias(&t))
            .unwrap_or_default();
    }

    fn entrar(&mut self, pasta: PathBuf) {
        self.pasta = pasta;
        self.selecionado = None;
        self.recarregar();
    }

    fn abrir(&mut self, caminho: &Path) {
        match estudio::ler_texto(caminho) {
            Ok(t) => {
                self.texto = t.clone();
                self.salvo = t;
                self.arquivo = Some(caminho.to_path_buf());
                self.sintaxe_de = 0;
                self.avisar(String::new(), false);
            }
            Err(e) => self.avisar(format!("{e:#}"), true),
        }
    }

    fn salvar(&mut self) {
        let destino = match &self.arquivo {
            Some(p) => p.clone(),
            None => {
                let nome = if self.salvar_como.trim().is_empty() { "main.rs" } else { self.salvar_como.trim() };
                if let Err(e) = estudio::nome_valido(nome) {
                    return self.avisar(format!("{e:#}"), true);
                }
                let p = self.pasta.join(nome);
                if p.exists() {
                    return self.avisar(format!("{} já existe: escolha outro nome", p.display()), true);
                }
                p
            }
        };
        match estudio::salvar(&destino, &self.texto) {
            Ok(()) => {
                self.salvo = self.texto.clone();
                self.arquivo = Some(destino.clone());
                self.avisar(format!("✔ {}", destino.display()), false);
                self.recarregar();
            }
            Err(e) => self.avisar(format!("{e:#}"), true),
        }
    }

    fn novo(&mut self, codigo: &str) {
        self.texto = codigo.to_string();
        self.salvo = String::new();
        self.arquivo = None;
        self.salvar_como = "main.rs".into();
        self.sintaxe_de = 0;
    }

    /// Confere a sintaxe só quando o texto mudou.
    fn conferir(&mut self) {
        let h = hash(&self.texto);
        if h == self.sintaxe_de {
            return;
        }
        self.sintaxe_de = h;
        self.sintaxe = match estudio::linguagem(self.arquivo.as_deref()) {
            "rs" => Some(estudio::conferir_rust(&self.texto)),
            "toml" => Some(estudio::conferir_toml(&self.texto).map_err(|m| ErroSintaxe { linha: 0, coluna: 0, mensagem: m })),
            _ => None,
        };
    }
}

impl StoreGui {
    /// Abre um código (exemplo da Biblioteca) como arquivo novo no Estúdio.
    pub(super) fn abrir_no_estudio(&mut self, codigo: &str) {
        self.estudio.novo(codigo);
        self.section = super::NavSection::Estudio;
    }

    pub(super) fn estudio_versao_recebida(&mut self, cargo_toml: PathBuf, nome: String, resultado: Result<String, String>) {
        let e = &mut self.estudio;
        e.dep_ocupado = false;
        let versao = match resultado {
            Ok(v) => v,
            Err(m) => return e.avisar(m, true),
        };
        let r = std::fs::read_to_string(&cargo_toml)
            .map_err(anyhow::Error::from)
            .and_then(|t| estudio::adicionar_dependencia(&t, &nome, &versao))
            .and_then(|novo| estudio::salvar(&cargo_toml, &novo).map(|_| novo));
        match r {
            Ok(novo) => {
                // Se o Cargo.toml está aberto no editor e sem alteração, mostra a versão nova.
                if e.arquivo.as_deref() == Some(cargo_toml.as_path()) && !e.sujo() {
                    e.texto = novo.clone();
                    e.salvo = novo;
                }
                e.dep_nome.clear();
                e.avisar(format!("✔ {nome} = \"{versao}\""), false);
                e.recarregar();
            }
            Err(err) => e.avisar(format!("{err:#}"), true),
        }
    }

    fn buscar_versao(&mut self, cargo_toml: PathBuf, nome: String) {
        self.estudio.dep_ocupado = true;
        let events = Arc::clone(&self.bg_events);
        self.rt.spawn(async move {
            let resultado = crate::crates_io::versao_estavel(&nome).await.map_err(|e| format!("{e:#}"));
            events.lock().unwrap().push(BgEvent::EstudioVersaoCrate { cargo_toml, nome, resultado });
        });
    }

    pub(super) fn render_estudio(&mut self, ui: &mut egui::Ui) {
        let mut e = std::mem::take(&mut self.estudio);
        if !e.iniciado {
            e.iniciado = true;
            let pasta = crate::learn::pasta_de_projetos();
            let _ = std::fs::create_dir_all(&pasta);
            e.entrar(pasta);
            e.novo(MODELOS[0].codigo);
        }
        e.conferir();

        // ─── Cabeçalho ───
        ui.horizontal(|ui| {
            brand::logo_badge(ui, 18.0);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(self.tr("🦀 Estúdio Rust")).size(20.0).strong().color(Color32::WHITE));
                    draw_pill(ui, &self.tr("Tudo dentro da RRS"), Color32::from_rgb(220, 105, 30));
                });
                ui.label(
                    RichText::new(self.tr(
                        "Escreva e organize código Rust sem terminal e sem outro programa: cores, conferência de sintaxe, projeto Cargo, dependências e calculadora.",
                    ))
                    .size(12.5)
                    .color(Color32::from_rgb(145, 160, 185)),
                );
            });
        });
        ui.add_space(8.0);

        let altura = ui.available_height();
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(290.0, altura),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    egui::ScrollArea::vertical().id_salt("estudio_lateral").show(ui, |ui| {
                        ui.set_width(280.0);
                        self.estudio_arquivos(ui, &mut e);
                        ui.add_space(6.0);
                        self.estudio_projeto(ui, &mut e);
                        self.estudio_dependencias(ui, &mut e);
                        self.estudio_calculadora(ui, &mut e);
                    });
                },
            );
            ui.separator();
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), altura),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| self.estudio_editor(ui, &mut e),
            );
        });

        self.estudio = e;
    }

    fn estudio_arquivos(&mut self, ui: &mut egui::Ui, e: &mut EstadoEstudio) {
        ui.label(RichText::new(self.tr("📁 Arquivos")).strong().color(Color32::WHITE));
        ui.label(RichText::new(e.pasta.display().to_string()).small().color(Color32::from_rgb(150, 165, 190)));
        ui.horizontal(|ui| {
            if ui.small_button(self.tr("⬆ Subir")).clicked() {
                if let Some(pai) = e.pasta.parent().map(Path::to_path_buf) {
                    e.entrar(pai);
                }
            }
            if ui.small_button(self.tr("🏠 Projetos")).clicked() {
                e.entrar(crate::learn::pasta_de_projetos());
            }
            if ui.small_button(self.tr("🔄 Atualizar")).clicked() {
                e.recarregar();
            }
        });
        egui::Frame::NONE
            .fill(Color32::from_rgb(16, 20, 28))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(32, 42, 60)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::ScrollArea::vertical().id_salt("estudio_lista").max_height(260.0).show(ui, |ui| {
                    if e.lista.is_empty() {
                        ui.label(RichText::new(self.tr("(pasta vazia)")).small().color(Color32::GRAY));
                    }
                    let mut entrar = None;
                    let mut abrir = None;
                    for item in &e.lista {
                        let icone = if item.pasta { "📁" } else { "📄" };
                        let marcado = e.selecionado.as_deref() == Some(item.caminho.as_path())
                            || e.arquivo.as_deref() == Some(item.caminho.as_path());
                        let r = ui.selectable_label(marcado, format!("{icone} {}", item.nome));
                        if r.clicked() {
                            if item.pasta {
                                entrar = Some(item.caminho.clone());
                            } else {
                                abrir = Some(item.caminho.clone());
                            }
                        }
                    }
                    if let Some(p) = entrar {
                        e.entrar(p);
                    }
                    if let Some(p) = abrir {
                        e.selecionado = Some(p.clone());
                        e.renomear_para = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                        if e.sujo() {
                            e.pendente_abrir = Some(p);
                        } else {
                            e.abrir(&p);
                        }
                    }
                });
            });

        // Ações no arquivo marcado
        if let Some(sel) = e.selecionado.clone() {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut e.renomear_para).desired_width(130.0));
                if ui.small_button(self.tr("✏ Renomear")).clicked() {
                    match estudio::renomear(&sel, &e.renomear_para) {
                        Ok(novo) => {
                            if e.arquivo.as_deref() == Some(sel.as_path()) {
                                e.arquivo = Some(novo.clone());
                            }
                            e.selecionado = Some(novo);
                            e.recarregar();
                        }
                        Err(err) => e.avisar(format!("{err:#}"), true),
                    }
                }
                if ui.small_button(self.tr("📋 Duplicar")).clicked() {
                    match estudio::copiar(&sel, &e.renomear_para) {
                        Ok(_) => e.recarregar(),
                        Err(err) => e.avisar(format!("{err:#}"), true),
                    }
                }
            });
        }

        // Criar
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut e.nome_novo).hint_text(self.tr("nome")).desired_width(110.0));
            if ui.small_button(self.tr("📄 Arquivo")).clicked() {
                match estudio::criar_arquivo(&e.pasta, &e.nome_novo) {
                    Ok(p) => {
                        e.nome_novo.clear();
                        e.recarregar();
                        if !e.sujo() {
                            e.abrir(&p);
                        }
                    }
                    Err(err) => e.avisar(format!("{err:#}"), true),
                }
            }
            if ui.small_button(self.tr("📁 Pasta")).clicked() {
                match estudio::criar_pasta(&e.pasta, &e.nome_novo) {
                    Ok(_) => {
                        e.nome_novo.clear();
                        e.recarregar();
                    }
                    Err(err) => e.avisar(format!("{err:#}"), true),
                }
            }
        });
        ui.label(RichText::new(self.tr("A RRS não apaga nem sobrescreve arquivos por aqui.")).small().color(Color32::GRAY));
    }

    fn estudio_projeto(&mut self, ui: &mut egui::Ui, e: &mut EstadoEstudio) {
        egui::CollapsingHeader::new(RichText::new(self.tr("📦 Novo projeto Cargo")).strong())
            .id_salt("estudio_projeto")
            .show(ui, |ui| {
                ui.add(egui::TextEdit::singleline(&mut e.projeto_nome).hint_text(self.tr("nome_do_projeto")).desired_width(240.0));
                ui.horizontal(|ui| {
                    ui.radio_value(&mut e.projeto_lib, false, self.tr("Programa (main.rs)"));
                    ui.radio_value(&mut e.projeto_lib, true, self.tr("Biblioteca (lib.rs)"));
                });
                if ui.button(self.tr("➕ Criar projeto aqui")).clicked() {
                    match estudio::criar_projeto(&e.pasta, &e.projeto_nome, !e.projeto_lib) {
                        Ok(raiz) => {
                            e.projeto_nome.clear();
                            let principal = raiz.join("src").join(if e.projeto_lib { "lib.rs" } else { "main.rs" });
                            e.entrar(raiz.join("src"));
                            if !e.sujo() {
                                e.abrir(&principal);
                            }
                            e.avisar(format!("✔ {}", raiz.display()), false);
                        }
                        Err(err) => e.avisar(format!("{err:#}"), true),
                    }
                }
                ui.label(
                    RichText::new(self.tr("Grava Cargo.toml, src e .gitignore como o cargo new, sem precisar do cargo."))
                        .small()
                        .color(Color32::GRAY),
                );
            });
    }

    fn estudio_dependencias(&mut self, ui: &mut egui::Ui, e: &mut EstadoEstudio) {
        let Some(raiz) = e.raiz_projeto.clone() else { return };
        let nome_proj = raiz.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        egui::CollapsingHeader::new(RichText::new(format!("{} {nome_proj}", self.tr("➕ Dependências de"))).strong())
            .id_salt("estudio_deps")
            .default_open(true)
            .show(ui, |ui| {
                if e.deps.is_empty() {
                    ui.label(RichText::new(self.tr("Nenhuma dependência ainda.")).small().color(Color32::GRAY));
                }
                for (n, v) in &e.deps {
                    ui.label(RichText::new(format!("{n} = {v}")).monospace().size(11.5));
                }
                ui.horizontal(|ui| {
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut e.dep_nome)
                            .hint_text(self.tr("crate (ex.: serde)"))
                            .desired_width(150.0),
                    );
                    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let pode = !e.dep_ocupado && crate::crates_io::is_valid_crate_name(e.dep_nome.trim());
                    if (ui.add_enabled(pode, egui::Button::new(self.tr("Adicionar"))).clicked() || (enter && pode))
                        && !e.dep_ocupado
                    {
                        let nome = e.dep_nome.trim().to_string();
                        e.dep_ocupado = true;
                        self.buscar_versao(raiz.join("Cargo.toml"), nome);
                    }
                    if e.dep_ocupado {
                        ui.spinner();
                    }
                });
                ui.label(
                    RichText::new(self.tr("Consulta a versão estável no crates.io e grava no Cargo.toml (mantém comentários)."))
                        .small()
                        .color(Color32::GRAY),
                );
            });
    }

    fn estudio_calculadora(&mut self, ui: &mut egui::Ui, e: &mut EstadoEstudio) {
        egui::CollapsingHeader::new(RichText::new(self.tr("🧮 Calculadora")).strong())
            .id_salt("estudio_calc")
            .show(ui, |ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(&mut e.calc)
                        .font(egui::TextStyle::Monospace)
                        .hint_text("(2 + 3) * 0xFF")
                        .desired_width(240.0),
                );
                if r.changed() {
                    e.calc_res = (!e.calc.trim().is_empty())
                        .then(|| estudio::calcular(&e.calc).map(estudio::formatar_resultado));
                }
                match &e.calc_res {
                    Some(Ok(v)) => {
                        ui.label(RichText::new(format!("= {v}")).monospace().strong().color(Color32::from_rgb(120, 220, 140)));
                    }
                    Some(Err(m)) => {
                        ui.label(RichText::new(m).small().color(Color32::from_rgb(240, 125, 110)));
                    }
                    None => {}
                }
                ui.label(
                    RichText::new(self.tr("+ - * / % ^, parênteses, 0x/0b/0o, pi, e, sqrt, sin, cos, ln, log10, min, max, pow"))
                        .small()
                        .color(Color32::GRAY),
                );
            });
    }

    fn estudio_editor(&mut self, ui: &mut egui::Ui, e: &mut EstadoEstudio) {
        // Barra do editor
        let salvar_atalho = ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S));
        ui.horizontal_wrapped(|ui| {
            let nome = e
                .arquivo
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| self.tr("(arquivo novo)"));
            let marca = if e.sujo() { " ●" } else { "" };
            ui.label(RichText::new(format!("{nome}{marca}")).strong().monospace().color(Color32::WHITE));
            if e.arquivo.is_none() {
                ui.add(egui::TextEdit::singleline(&mut e.salvar_como).desired_width(110.0).hint_text("main.rs"));
            }
            if ui.button(self.tr("💾 Salvar")).on_hover_text("Ctrl+S").clicked() || salvar_atalho {
                e.salvar();
            }
            let mut escolhido = None;
            egui::ComboBox::from_id_salt("estudio_modelos")
                .selected_text(self.tr("📋 Modelos"))
                .width(230.0)
                .show_ui(ui, |ui| {
                    for (i, m) in MODELOS.iter().enumerate() {
                        if ui.selectable_label(false, self.tr(m.nome)).clicked() {
                            escolhido = Some(i);
                        }
                    }
                });
            if let Some(i) = escolhido {
                if e.sujo() && e.arquivo.is_some() {
                    e.avisar(self.tr("Salve o arquivo antes de abrir um modelo."), true);
                } else {
                    e.novo(MODELOS[i].codigo);
                }
            }
            if ui.button(self.tr("📄 Novo")).clicked() {
                if e.sujo() && e.arquivo.is_some() {
                    e.avisar(self.tr("Salve o arquivo antes de começar outro."), true);
                } else {
                    e.novo("fn main() {\n    \n}\n");
                }
            }
            if ui.button(self.tr("📋 Copiar")).clicked() {
                ui.ctx().copy_text(e.texto.clone());
                e.avisar(self.tr("Código copiado para a área de transferência."), false);
            }
        });

        // Troca de arquivo com alteração sem salvar
        if let Some(p) = e.pendente_abrir.clone() {
            ui.horizontal(|ui| {
                ui.colored_label(Color32::from_rgb(240, 180, 80), self.tr("⚠ Há alterações sem salvar."));
                if ui.button(self.tr("Salvar e abrir")).clicked() {
                    e.salvar();
                    if !e.sujo() {
                        e.abrir(&p);
                    }
                    e.pendente_abrir = None;
                }
                if ui.button(self.tr("Descartar e abrir")).clicked() {
                    e.abrir(&p);
                    e.pendente_abrir = None;
                }
                if ui.button(self.tr("Cancelar")).clicked() {
                    e.pendente_abrir = None;
                }
            });
        }

        // Linha de estado: sintaxe e mensagens
        let (txt, cor) = match &e.sintaxe {
            Some(Ok(())) => (self.tr("✔ Sintaxe ok (tipos e empréstimos só o compilador confere)"), Color32::from_rgb(120, 220, 140)),
            Some(Err(err)) if err.linha > 0 => (
                format!("✖ {} {}, {} {}: {}", self.tr("Linha"), err.linha, self.tr("coluna"), err.coluna, err.mensagem),
                Color32::from_rgb(240, 125, 110),
            ),
            Some(Err(err)) => (format!("✖ {}", err.mensagem), Color32::from_rgb(240, 125, 110)),
            None => (String::new(), Color32::GRAY),
        };
        if !txt.is_empty() {
            ui.label(RichText::new(txt).size(12.0).color(cor));
        }
        if !e.msg.is_empty() {
            let cor = if e.msg_erro { Color32::from_rgb(240, 125, 110) } else { Color32::from_rgb(150, 165, 190) };
            ui.label(RichText::new(&e.msg).size(12.0).color(cor));
        }

        // Editor com cores
        let linguagem = estudio::linguagem(e.arquivo.as_deref());
        let tema = egui_extras::syntax_highlighting::CodeTheme::from_memory(ui.ctx(), ui.style());
        let mut layouter = |ui: &egui::Ui, texto: &str, largura: f32| {
            let mut job = egui_extras::syntax_highlighting::highlight(ui.ctx(), ui.style(), &tema, texto, linguagem);
            job.wrap.max_width = largura;
            ui.fonts(|f| f.layout_job(job))
        };
        let altura = ui.available_height().max(200.0);
        egui::Frame::NONE
            .fill(Color32::from_rgb(14, 17, 24))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(32, 42, 60)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("estudio_editor").max_height(altura - 14.0).show(ui, |ui| {
                    let linhas = ((altura - 20.0) / ui.text_style_height(&egui::TextStyle::Monospace)).max(10.0) as usize;
                    ui.add(
                        egui::TextEdit::multiline(&mut e.texto)
                            .id_salt("estudio_texto")
                            .code_editor()
                            .desired_rows(linhas)
                            .desired_width(f32::INFINITY)
                            .lock_focus(true)
                            .layouter(&mut layouter),
                    );
                });
            });
    }
}
