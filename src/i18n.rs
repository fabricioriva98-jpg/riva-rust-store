//! Idioma da interface (português ou inglês). Os textos ficam em português no código e passam por
//! `tr`; a tabela abaixo dá a versão em inglês. Um teste confere que todo `tr("...")` do código tem
//! tradução e que a tabela não tem entradas sobrando.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Pt,
    En,
}

pub const SETTING_LANG: &str = "idioma";

impl Lang {
    pub fn from_setting(value: Option<&str>) -> Lang {
        match value.map(|v| v.trim().to_lowercase()) {
            Some(v) if v == "en" => Lang::En,
            _ => Lang::Pt,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Pt => "pt",
            Lang::En => "en",
        }
    }
}

pub fn tr(lang: Lang, pt: &str) -> String {
    if lang == Lang::En {
        if let Some((_, en)) = TABLE.iter().find(|(k, _)| *k == pt) {
            return (*en).to_string();
        }
    }
    pt.to_string()
}

/// (português, inglês)
pub static TABLE: &[(&str, &str)] = &[
    // Atualização da RRS e pré-releases
    ("🔄 Atualização da RRS", "🔄 RRS update"),
    ("Versão instalada:", "Installed version:"),
    ("🔎 Procurar atualização", "🔎 Check for update"),
    ("Procurando...", "Checking..."),
    ("Você já está na versão mais nova.", "You already have the newest version."),
    ("⬇ Baixar e atualizar", "⬇ Download and update"),
    ("Atualizando...", "Updating..."),
    ("Só atualiza se o SHA-256 do arquivo conferir com o publicado pelo GitHub. Depois, feche e abra a RRS.", "Only updates if the file's SHA-256 matches the one published by GitHub. Then close and reopen RRS."),
    ("Incluir pré-releases ao procurar atualizações", "Include pre-releases when checking for updates"),
    ("Pré-releases são versões de teste: chegam antes, mas podem ter erros.", "Pre-releases are test versions: they arrive earlier but may have bugs."),
    // Barra lateral
    ("🛡 CATÁLOGO VERIFICADO", "🛡 VERIFIED CATALOG"),
    ("EXPLORAR LOJA", "EXPLORE"),
    ("Vitrine & Destaques", "Storefront & Featured"),
    ("Feito em Rust", "Made in Rust"),
    ("Engenharia Reversa", "Reverse Engineering"),
    ("Jogos & Ports", "Games & Ports"),
    ("Emuladores & Retrô", "Emulators & Retro"),
    ("IA Local & Apps", "Local AI & Apps"),
    ("Ferramentas & RE", "Tools & RE"),
    ("ESTÚDIO RUST", "RUST STUDIO"),
    ("🦀  Tradutor C/C++ ➔ Rust", "🦀  C/C++ ➔ Rust Translator"),
    ("🛡 Só Verificados (70+)", "🛡 Trusted only (70+)"),
    ("🔄 Checar Atualizações", "🔄 Check for Updates"),
    ("📌 Instalar RRS no PC", "📌 Install RRS on this PC"),
    (
        "Instala a RRS no Windows e cria atalhos na Área de Trabalho, Menu Iniciar e terminal (comando 'rrs').",
        "Installs RRS on Windows and creates Desktop, Start Menu and terminal ('rrs' command) shortcuts.",
    ),
    // Barra superior
    ("Buscar jogos, ports de engenharia reversa, emuladores, IA, apps...", "Search games, reverse-engineering ports, emulators, AI, apps..."),
    ("Plataforma:", "Platform:"),
    ("Ordenar:", "Sort:"),
    ("Mais Populares", "Most Popular"),
    ("Maior Confiança", "Highest Trust"),
    ("Nome (A-Z)", "Name (A-Z)"),
    ("Mais Recentes", "Most Recent"),
    ("⊞ Grade", "⊞ Grid"),
    ("☰ Lista", "☰ List"),
    ("Limpar busca", "Clear search"),
    ("Adicionar dono/repo do GitHub", "Add owner/repo from GitHub"),
    ("+ Verificar Repo", "+ Verify Repo"),
    // Configurações
    ("🔑 GITHUB_TOKEN:", "🔑 GITHUB_TOKEN:"),
    ("Opcional (5000 req/h no GitHub)", "Optional (5000 req/h on GitHub)"),
    ("Opcional (consulta VirusTotal)", "Optional (VirusTotal lookups)"),
    ("💾 Salvar Chaves", "💾 Save Keys"),
    ("https://.../catalog.json (com catalog.json.sig ao lado)", "https://.../catalog.json (with catalog.json.sig next to it)"),
    ("🔄 Salvar e atualizar", "🔄 Save and update"),
    ("Arquivo rrs-biblioteca.json", "rrs-biblioteca.json file"),
    ("📤 Exportar biblioteca", "📤 Export library"),
    (
        "Salva a lista de apps instalados e o tempo de jogo, para reinstalar em outro PC",
        "Saves the list of installed apps and playtime, to reinstall on another PC",
    ),
    ("📥 Importar biblioteca", "📥 Import library"),
    (
        "Lê um rrs-biblioteca.json de outro PC: os apps entram em Biblioteca › Para reinstalar",
        "Reads an rrs-biblioteca.json from another PC: the apps go to Library › To reinstall",
    ),
    ("📦 Catálogo Local:", "📦 Local catalog:"),
    ("itens carregados", "items loaded"),
    ("📤 Exportar Catálogo JSON", "📤 Export catalog JSON"),
    ("📥 Reimportar catalog.json", "📥 Reimport catalog.json"),
    ("📁 Abrir Pasta do Catálogo", "📁 Open catalog folder"),
    // Rodapé
    ("na fila", "queued"),
    ("projetos verificados no catálogo", "verified projects in the catalog"),
    // Vitrine
    ("★ DESTAQUE", "★ FEATURED"),
    ("🦀 Rust", "🦀 Rust"),
    ("estrelas", "stars"),
    ("Versão", "Version"),
    ("Plataformas:", "Platforms:"),
    ("📦 Ver na Loja & Baixar com SHA-256", "📦 View & Download with SHA-256"),
    ("◀ Anterior", "◀ Previous"),
    ("Próximo ▶", "Next ▶"),
    ("Ver todos →", "See all →"),
    ("🦀 Feito em Rust", "🦀 Made in Rust"),
    ("Apps e jogos escritos em Rust, a linguagem que dá nome à loja.", "Apps and games written in Rust, the language behind the store's name."),
    ("🆕 Lançados recentemente", "🆕 Recently released"),
    ("Versões publicadas há menos tempo no GitHub.", "Most recently published versions on GitHub."),
    ("🆕 Atualizados recentemente", "🆕 Recently updated"),
    (
        "Projetos com código atualizado há menos tempo (data do último commit no GitHub).",
        "Projects with the most recent code changes (date of the last commit on GitHub).",
    ),
    ("🏛 Clássicos dos anos 90, recriados", "🏛 '90s classics, recreated"),
    ("Motores refeitos pela comunidade para jogar os originais em PCs atuais.", "Community-rebuilt engines to play the originals on modern PCs."),
    ("🧠 IA no seu PC, sem nuvem", "🧠 AI on your PC, no cloud"),
    ("Modelos e ferramentas de IA que rodam localmente.", "AI models and tools that run locally."),
    ("🎬 Kit do criador de conteúdo", "🎬 Content creator kit"),
    ("Gravar, editar, converter e publicar vídeo e áudio.", "Record, edit, convert and publish video and audio."),
    ("🔐 Privacidade e controle dos seus dados", "🔐 Privacy and control of your data"),
    (
        "Senhas, sincronização e acesso remoto sem depender de serviços fechados.",
        "Passwords, sync and remote access without depending on closed services.",
    ),
    ("🧬 Jogos de Engenharia Reversa — Ports Nativos, Decompilações & Recompilações", "🧬 Reverse-Engineered Games — Native Ports, Decompilations & Recompilations"),
    (
        "Motores nativos de PC reconstruídos pela comunidade (60+ FPS, widescreen, mods) — 100% verificados.",
        "Native PC engines rebuilt by the community (60+ FPS, widescreen, mods).",
    ),
    ("🔬 Aplicativos de Engenharia Reversa & Análise Binária", "🔬 Reverse Engineering & Binary Analysis Apps"),
    ("Descompiladores, debuggers e analisadores hexadecimais oficiais de código aberto.", "Official open-source decompilers, debuggers and hex analyzers."),
    ("🕹 Emuladores & Plataformas Retrô Verificadas", "🕹 Emulators & Retro Platforms"),
    ("Emuladores oficiais de alta performance com código aberto e hashes verificados.", "Official high-performance open-source emulators."),
    ("🤖 IA Local & Aplicativos Essenciais para PC", "🤖 Local AI & Essential PC Apps"),
    (
        "Modelos de IA offline, upscalers de imagem, gravação de vídeo e utilitários consagrados.",
        "Offline AI models, image upscalers, video recording and well-known utilities.",
    ),
    ("🎮 Jogos Completos 100% Gratuitos (Prontos para Jogar)", "🎮 Complete Free Games (Ready to Play)"),
    ("Jogos completos de código aberto que não exigem arquivos externos.", "Complete open-source games that need no external files."),
    // Seções
    ("🔎 Resultados da Busca", "🔎 Search Results"),
    ("Projetos verificados encontrados no catálogo.", "Verified projects found in the catalog."),
    (
        "Apps e jogos cuja linguagem principal no GitHub é Rust (segurança de memória sem coletor de lixo).",
        "Apps and games whose main language on GitHub is Rust (memory safety without a garbage collector).",
    ),
    ("🧬 Central de Engenharia Reversa (Jogos & Aplicativos Verificados)", "🧬 Reverse Engineering Hub (Games & Apps)"),
    (
        "Ports nativos de PC, recompilações estáticas, decompilações e ferramentas de engenharia reversa.",
        "Native PC ports, static recompilations, decompilations and reverse-engineering tools.",
    ),
    ("🎮 Catálogo de Jogos & Ports Nativos", "🎮 Games & Native Ports"),
    ("Jogos gratuitos completos e motores reconstruídos por engenharia reversa.", "Complete free games and engines rebuilt through reverse engineering."),
    ("🕹 Emuladores & Plataformas Retrô", "🕹 Emulators & Retro Platforms"),
    ("Emuladores verificados diretamente dos repositórios oficiais dos desenvolvedores.", "Emulators straight from the developers' official repositories."),
    ("🤖 IA Local & Aplicativos Desktop", "🤖 Local AI & Desktop Apps"),
    ("Ferramentas de Inteligência Artificial offline, mídia e produtividade.", "Offline AI, media and productivity tools."),
    ("🛠 Motores de Jogos, Ferramentas & Engenharia Reversa", "🛠 Game Engines, Tools & Reverse Engineering"),
    ("Engines, editores de nível, descompiladores e analisadores binários.", "Engines, level editors, decompilers and binary analyzers."),
    ("📦 Minha Biblioteca (Instalados neste PC)", "📦 My Library (Installed on this PC)"),
    (
        "Gerencie seus jogos e aplicativos baixados, confira integridade SHA-256 e atualizações.",
        "Manage your downloaded games and apps, check SHA-256 integrity and updates.",
    ),
    ("🦀 Tradutor C/C++ ➔ Rust", "🦀 C/C++ ➔ Rust Translator"),
    ("Mostrar:", "Show:"),
    ("Todos de Eng. Reversa", "All reverse engineering"),
    ("🧬 Jogos (Ports, Decompilações & Recompilações)", "🧬 Games (Ports, Decompilations & Recompilations)"),
    ("🔬 Aplicativos & Ferramentas (Ghidra, ImHex, x64dbg)", "🔬 Apps & Tools (Ghidra, ImHex, x64dbg)"),
    ("⬆ Atualizar Todos os Aplicativos", "⬆ Update All Apps"),
    ("Filtro:", "Filter:"),
    ("Todos", "All"),
    ("🎮 Jogos", "🎮 Games"),
    ("🧬 Ports RE", "🧬 RE Ports"),
    ("🔬 Ferramentas RE", "🔬 RE Tools"),
    ("🤖 IA Local", "🤖 Local AI"),
    ("🕹 Emuladores", "🕹 Emulators"),
    ("📱 Apps", "📱 Apps"),
    ("🛠 Engines", "🛠 Engines"),
    ("Nenhum item encontrado nesta seção com os filtros atuais.", "No items in this section with the current filters."),
    ("🔁 Para reinstalar", "🔁 To reinstall"),
    (
        "Vindos de uma biblioteca importada. Abra cada um e baixe; o tempo de jogo volta junto.",
        "From an imported library. Open each one and download it; the playtime comes back too.",
    ),
    ("Fora do catálogo local (adicione pelo campo \"Adicionar dono/repo\"):", "Not in the local catalog (add them with the \"Add owner/repo\" field):"),
    // Cards
    ("PORT / RECOMP", "PORT / RECOMP"),
    ("ENG. REVERSA", "REVERSE ENG."),
    ("EMULADOR", "EMULATOR"),
    ("IA LOCAL", "LOCAL AI"),
    ("JOGO GRÁTIS", "FREE GAME"),
    ("APLICATIVO", "APP"),
    ("FERRAMENTA", "TOOL"),
    ("TERMINAL", "TERMINAL"),
    ("ITEM", "ITEM"),
    ("⬆ Atualizar", "⬆ Update"),
    ("✔ Instalado", "✔ Installed"),
    ("Obter", "Get"),
    ("🏗 Atestado", "🏗 Attested"),
    ("⬆ ATUALIZAÇÃO", "⬆ UPDATE"),
    ("Boa reputação", "Good reputation"),
    ("Atenção", "Caution"),
    ("Alto Risco", "High Risk"),
    // Painel de detalhes
    ("A nota vem só de dados públicos do repositório (idade, atividade, estrelas, licença, releases). Não é antivírus nem auditoria do código: confira o SHA-256 e o VirusTotal antes de instalar.", "The score only uses public repository data (age, activity, stars, license, releases). It is not an antivirus scan or a code audit: check the SHA-256 and VirusTotal before installing."),
    ("Esperar uma versão nova completar:", "Wait for a new release to be at least:"),
    ("na hora", "right away"),
    ("1 dia", "1 day"),
    ("3 dias", "3 days"),
    ("7 dias", "7 days"),
    ("Versões recém-publicadas às vezes saem com erro ou são retiradas e trocadas. Esperar alguns dias deixa outras pessoas testarem antes (ideia do Obtainium).", "Freshly published releases are sometimes broken or pulled and replaced. Waiting a few days lets other people test them first (idea from Obtainium)."),
    ("Licença:", "License:"),
    ("não informada", "not stated"),
    ("GitHub Oficial ↗", "Official GitHub ↗"),
    ("Linguagem:", "Language:"),
    ("🏗 Atestado de build: presente", "🏗 Build attestation: present"),
    ("🏗 Sem atestado de build", "🏗 No build attestation"),
    ("🏗 Atestado de build: não consultado (use \"Revalidar no GitHub\")", "🏗 Build attestation: not checked (use \"Recheck on GitHub\")"),
    ("🔁 Na lista para reinstalar (biblioteca importada)", "🔁 On the reinstall list (imported library)"),
    ("Ao baixar, o tempo de jogo do outro PC volta junto.", "When you download it, the playtime from the other PC comes back."),
    ("Tirar da lista", "Remove from list"),
    ("🧬 Port / Recompilação por Engenharia Reversa", "🧬 Reverse-Engineered Port / Recompilation"),
    (
        "Este projeto recria o motor do jogo para PC a partir de engenharia reversa e não inclui os arquivos do jogo. Para jogos originalmente comerciais, o programa pede a sua cópia/ROM original na primeira abertura.",
        "This project rebuilds the game engine for PC through reverse engineering and does not include the game files. For originally commercial games, it asks for your own copy/ROM on first launch.",
    ),
    ("📦 Obter Aplicativo — Versão", "📦 Get App — Version"),
    ("Nenhum instalador encontrado nesta Release.", "No installer found in this release."),
    ("Instalador selecionado:", "Selected installer:"),
    ("★ Recomendado p/ seu PC: ", "★ Recommended for your PC: "),
    ("✔ SHA-256 Oficial do GitHub:", "✔ Official GitHub SHA-256:"),
    ("• O hash SHA-256 será calculado e registrado durante o download.", "• The SHA-256 hash will be computed and recorded during the download."),
    ("⏳ Na fila de downloads...", "⏳ In the download queue..."),
    ("⬆ Atualizar para", "⬆ Update to"),
    ("Verificar SHA-256", "Verify SHA-256"),
    ("⬇ Baixar & Verificar SHA-256 Automaticamente", "⬇ Download & Verify SHA-256 Automatically"),
    ("Instalado:", "Installed:"),
    ("Nova versão disponível:", "New version available:"),
    ("✔ Pronto no PC — Versão", "✔ Ready on this PC — Version"),
    ("confirmado c/ GitHub", "confirmed with GitHub"),
    ("calculado", "computed"),
    ("Baixado em:", "Downloaded on:"),
    ("⏱ Tempo de Jogo:", "⏱ Playtime:"),
    ("📅 Última vez:", "📅 Last played:"),
    ("▶ JOGAR AGORA", "▶ PLAY NOW"),
    ("▶ ABRIR APLICATIVO", "▶ OPEN APP"),
    ("📂 Abrir Pasta", "📂 Open Folder"),
    ("🛡️ Windows Defender", "🛡️ Windows Defender"),
    ("Executa uma varredura nativa do Windows Defender no arquivo baixado sem custos", "Runs a free native Windows Defender scan on the downloaded file"),
    ("⚠ Confirmar remoção", "⚠ Confirm removal"),
    ("🗑 Desinstalar", "🗑 Uninstall"),
    ("Apaga a pasta do app em downloads\\ e tira da biblioteca.", "Deletes the app's folder in downloads\\ and removes it from the library."),
    ("removido do computador.", "removed from this computer."),
    ("Instale uma versão anterior se a mais nova der problema no seu PC.", "Install an older version if the newest one has problems on your PC."),
    ("Carregar versões do GitHub", "Load versions from GitHub"),
    ("Nenhuma release publicada.", "No published releases."),
    ("pré-lançamento", "pre-release"),
    ("mais recente", "latest"),
    ("instalada", "installed"),
    ("SHA-256 conferido com o GitHub", "SHA-256 checked against GitHub"),
    ("release sem SHA-256 do GitHub (só calculado)", "release without a GitHub SHA-256 (computed only)"),
    ("⬇ Baixar", "⬇ Download"),
    ("sem instalador", "no installer"),
    ("🛡 Auditoria de Precedentes", "🛡 Track Record Audit"),
    ("Reputação do repositório:", "Repository reputation:"),
    ("🔄 Revalidar no GitHub", "🔄 Recheck on GitHub"),
    ("🔍 Checar no VirusTotal", "🔍 Check on VirusTotal"),
    ("Consulta os hashes oficiais da Release no VirusTotal sem baixar o arquivo", "Looks up the release's official hashes on VirusTotal without downloading the file"),
    // Tradutor
    ("🦀 Tradutor de C / C++ para Rust — RRS Studio", "🦀 C / C++ to Rust Translator — RRS Studio"),
    ("OFFLINE & INSTANTÂNEO", "OFFLINE & INSTANT"),
    ("VALIDADOR RUSTC INTEGRADO", "BUILT-IN RUSTC CHECK"),
    (
        "Converta estruturas, classes, headers de engenharia reversa, ponteiros, loops e containers STL (std::vector, std::string) de C/C++ para Rust.",
        "Convert structs, classes, reverse-engineering headers, pointers, loops and STL containers (std::vector, std::string) from C/C++ to Rust.",
    ),
    ("Modo de Conversão:", "Conversion mode:"),
    ("🦀 Rust Idiomático & Seguro (Vec, String, &mut)", "🦀 Idiomatic & Safe Rust (Vec, String, &mut)"),
    ("🔗 FFI / ABI C (#[repr(C)], *mut T, extern \"C\")", "🔗 FFI / C ABI (#[repr(C)], *mut T, extern \"C\")"),
    ("Exemplos:", "Examples:"),
    ("Exemplo", "Example"),
    ("⚡ Traduzir", "⚡ Translate"),
    ("✔ Validar Sintaxe no rustc", "✔ Check with rustc"),
    ("Compila o código Rust gerado usando o rustc local para garantir que não há erros", "Compiles the generated Rust code with the local rustc to make sure there are no errors"),
    ("📋 Copiar Rust", "📋 Copy Rust"),
    ("Arquivo (.c/.cpp/.h/.rs):", "File (.c/.cpp/.h/.rs):"),
    ("Caminho de arquivo para carregar (.cpp/.h) ou salvar (.rs)", "File path to load (.cpp/.h) or save (.rs)"),
    ("📂 Carregar C/C++", "📂 Load C/C++"),
    ("💾 Salvar .rs", "💾 Save .rs"),
    ("📦 Gerar Projeto Cargo", "📦 Create Cargo Project"),
    ("Cria uma pasta completa com Cargo.toml e src/main.rs pronta para 'cargo run'", "Creates a full folder with Cargo.toml and src/main.rs ready for 'cargo run'"),
    ("ENTRADA C / C++", "C / C++ INPUT"),
    ("Cole seu código .c, .cpp, .h ou .hpp abaixo (tradução em tempo real)", "Paste your .c, .cpp, .h or .hpp code below (live translation)"),
    ("SAÍDA RUST (.RS)", "RUST OUTPUT (.RS)"),
    ("Você também pode editar o código Rust gerado antes de validar/salvar", "You can also edit the generated Rust code before checking/saving"),
    ("📋 Notas de Conversão & Verificação do Compilador", "📋 Conversion Notes & Compiler Check"),
    ("Diagnóstico do rustc:", "rustc diagnostics:"),
    // Fase 2: Windows, saves, winget
    ("apps do catálogo encontrados no Windows", "catalog apps found on Windows"),
    ("🖥 Instalados no Windows fora da RRS", "🖥 Installed on Windows outside RRS"),
    ("🔄 Procurar de novo", "🔄 Scan again"),
    ("🔎 Procurar apps instalados no Windows", "🔎 Scan apps installed on Windows"),
    (
        "Lê a lista de programas do Windows e mostra os que também estão no catálogo, com aviso de versão nova.",
        "Reads the Windows program list and shows the ones that are also in the catalog, flagging new versions.",
    ),
    ("programas no Windows", "programs on Windows"),
    ("reconhecidos no catálogo", "recognized in the catalog"),
    ("no PC:", "on PC:"),
    ("catálogo:", "catalog:"),
    ("⬆ versão nova", "⬆ new version"),
    ("✔ em dia", "✔ up to date"),
    ("Ver na loja", "View in store"),
    ("💾 Saves e configurações", "💾 Saves & settings"),
    (
        "Aponte a pasta onde o jogo guarda os saves. A RRS faz uma cópia compactada quando o jogo fecha.",
        "Point to the folder where the game keeps its saves. RRS makes a zipped copy when the game closes.",
    ),
    ("Salvar pasta", "Save folder"),
    ("✔ Pasta de saves guardada.", "✔ Save folder stored."),
    ("Fazer backup agora", "Back up now"),
    ("backup(s); os mais recentes:", "backup(s); the most recent:"),
    ("⚠ Confirmar", "⚠ Confirm"),
    ("Restaurar", "Restore"),
    (
        "Substitui os saves atuais pelos do backup. Antes, guarda os atuais num backup \"antes-de-restaurar\".",
        "Replaces the current saves with the backup. First it stores the current ones in a \"before-restore\" backup.",
    ),
    ("📦 Também no winget", "📦 Also on winget"),
    ("Buscar no winget", "Search winget"),
    ("Procura o termo no catálogo do winget, o gerenciador de pacotes do Windows.", "Searches the term in the catalog of winget, the Windows package manager."),
    (
        "O winget baixa e confere o SHA-256 do manifesto da Microsoft. Esses pacotes não passam pela auditoria de precedentes da RRS.",
        "winget downloads and checks the SHA-256 from Microsoft's manifest. These packages do not go through the RRS track-record audit.",
    ),
    ("Nada encontrado no winget.", "Nothing found on winget."),
    ("⚠ Confirmar instalação", "⚠ Confirm install"),
    ("Instalar via winget", "Install with winget"),
    // Fase 3: outras lojas, modo TV, terminal, atestado, sandbox, IA
    ("Terminal (Rust)", "Terminal (Rust)"),
    ("⌨ Terminal (Rust)", "⌨ Terminal (Rust)"),
    (
        "Ferramentas de linha de comando já compiladas, baixadas da release oficial e conferidas pelo SHA-256.",
        "Prebuilt command-line tools, downloaded from the official release and checked by SHA-256.",
    ),
    ("Adicionar ferramenta pelo nome do crate (crates.io)", "Add a tool by its crate name (crates.io)"),
    ("Buscar no crates.io", "Look up on crates.io"),
    (
        "Descobre o repositório do crate e verifica a release como qualquer app da loja; baixa o binário pronto, sem compilar.",
        "Finds the crate's repository and checks the release like any store app; downloads the prebuilt binary, no compiling.",
    ),
    ("⌨ Adicionar ao terminal", "⌨ Add to terminal"),
    ("Copia o executável para a pasta bin da RRS e coloca essa pasta no PATH do usuário.", "Copies the executable into the RRS bin folder and adds that folder to the user PATH."),
    ("pronto; abra um terminal novo para usar.", "ready; open a new terminal to use it."),
    ("▶ Jogar", "▶ Play"),
    ("jogos encontrados em outras lojas", "games found in other stores"),
    ("🔏 Conferir atestado (gh)", "🔏 Verify attestation (gh)"),
    (
        "Usa o GitHub CLI para conferir a assinatura do atestado de build deste arquivo e o repositório de origem.",
        "Uses the GitHub CLI to verify this file's build attestation signature and its source repository.",
    ),
    (
        "✔ Atestado conferido pelo GitHub CLI: assinatura válida e arquivo gerado por este repositório.",
        "✔ Attestation verified by the GitHub CLI: valid signature and file built by this repository.",
    ),
    ("O GitHub CLI recusou o atestado:", "The GitHub CLI rejected the attestation:"),
    ("Não conferido:", "Not verified:"),
    ("🧪 Abrir no Windows Sandbox", "🧪 Open in Windows Sandbox"),
    (
        "Abre o instalador numa máquina descartável do Windows; ao fechar o Sandbox, tudo o que rodou lá some.",
        "Opens the installer in a disposable Windows machine; when you close the Sandbox, everything that ran there is gone.",
    ),
    ("🧪 Windows Sandbox aberto com o arquivo (pasta só para leitura).", "🧪 Windows Sandbox opened with the file (read-only folder)."),
    ("Opcional (tradutor com IA)", "Optional (AI translator)"),
    ("⏳ Traduzindo com IA...", "⏳ Translating with AI..."),
    ("🤖 Traduzir com IA (Claude)", "🤖 Translate with AI (Claude)"),
    (
        "Envia o código para a API do Claude com a sua chave (cada tradução é cobrada), compila com o rustc e devolve os erros ao modelo até compilar (até 4 tentativas).",
        "Sends the code to the Claude API with your key (each translation is billed), compiles it with rustc and sends the errors back to the model until it compiles (up to 4 attempts).",
    ),
    ("Para usar, salve a chave da API do Claude em Configurações.", "To use it, save your Claude API key in Settings."),
    ("Traduzido com IA:", "Translated with AI:"),
    ("rodada(s)", "round(s)"),
    ("✔ Compila no rustc (verificado pela RRS).", "✔ Compiles with rustc (checked by RRS)."),
    ("✘ Não compilou depois de todas as tentativas; veja o diagnóstico abaixo.", "✘ Did not compile after all attempts; see the diagnostics below."),
    ("Ocorrências de unsafe:", "unsafe occurrences:"),
    ("✔ Código Rust validado pelo rustc.", "✔ Rust code checked by rustc."),
    ("Tradução com IA concluída.", "AI translation finished."),
    ("Tradução com IA falhou:", "AI translation failed:"),
    (
        "Atualiza o progresso de downloads e tarefas com menos frequência. Parada, a loja não usa o processador.",
        "Updates download and task progress less often. When idle, the store uses no CPU.",
    ),
    (
        "Equilíbrio entre fluidez e consumo durante downloads e tarefas. Parada, a loja não usa o processador.",
        "Balance between smoothness and power use during downloads and tasks. When idle, the store uses no CPU.",
    ),
    (
        "Progresso de downloads e tarefas mais fluido; gasta mais processador só enquanto algo está em andamento.",
        "Smoother download and task progress; uses more CPU only while something is running.",
    ),
    ("⏳ Detectando a toolchain Rust e os editores...", "⏳ Detecting the Rust toolchain and code editors..."),
    ("Encerra a compilação ou o programa (para sozinho depois de 10 s rodando).", "Stops the compiler or the program (it stops by itself after 10 s running)."),
    ("Encerra o comando e os programas que ele abriu.", "Stops the command and the programs it started."),
    ("Instalando rust-analyzer no VS Code...", "Installing rust-analyzer in VS Code..."),
    (
        "Os comandos rodam no PowerShell com as permissões da sua conta. Cole só comandos em que você confia. Tempo máximo: 30 min por comando.",
        "Commands run in PowerShell with your account's permissions. Only paste commands you trust. Time limit: 30 min per command.",
    ),
    ("Pasta não encontrada:", "Folder not found:"),
    ("Usar pasta", "Use folder"),
    ("Volta para a pasta Projetos Rust, dentro de Documentos.", "Goes back to the Rust Projects folder inside Documents."),
    ("⏹ Parar", "⏹ Stop"),
    // Configurações, conta do GitHub, perfil, conquistas e comunidade
    ("A nota de confiança é um indicador de precedentes, não uma garantia de segurança.", "The trust score is an indicator of track record, not a guarantee of safety."),
    ("Abrir Issues ↗", "Open Issues ↗"),
    ("Abrir no GitHub ↗", "Open on GitHub ↗"),
    (
        "Ainda não há repositório da comunidade RRS. Crie um repositório público no GitHub, ligue as Discussions e informe em Configurações › Central de bate-papo. As conversas de cada app já funcionam pela aba do app selecionado.",
        "There is no RRS community repository yet. Create a public repository on GitHub, turn on Discussions and enter it in Settings › Chat hub. Each app's conversations already work from the selected app's tab.",
    ),
    ("Cancelar", "Cancel"),
    ("Chaves de API salvas no banco local.", "API keys saved in the local database."),
    ("Client ID do OAuth App:", "OAuth App Client ID:"),
    ("Como registrar o OAuth App (uma vez, uns 5 minutos)", "How to register the OAuth App (once, about 5 minutes)"),
    ("1. No GitHub: Settings › Developer settings › OAuth Apps › New OAuth App.", "1. On GitHub: Settings › Developer settings › OAuth Apps › New OAuth App."),
    (
        "2. Nome: RRS - Riva Rust Store. Homepage URL: o seu perfil (https://github.com/seu-usuario). Authorization callback URL: http://127.0.0.1 (não é usado).",
        "2. Name: RRS - Riva Rust Store. Homepage URL: your profile (https://github.com/your-user). Authorization callback URL: http://127.0.0.1 (not used).",
    ),
    ("3. Marque \"Enable Device Flow\" e clique em Register application.", "3. Tick \"Enable Device Flow\" and click Register application."),
    (
        "4. Copie o Client ID (não é segredo) e cole no campo acima. Não é preciso gerar Client secret.",
        "4. Copy the Client ID (it is not a secret) and paste it in the field above. No Client secret is needed.",
    ),
    ("Compartilhar com amigos por link", "Share with friends by link"),
    ("Conectado ao GitHub como", "Connected to GitHub as"),
    ("Conta do GitHub", "GitHub account"),
    (
        "Conversas no GitHub Discussions. Ler é aqui; responder e abrir conversa nova é no site do GitHub.",
        "Conversations on GitHub Discussions. You read them here; replying and starting a new one happen on the GitHub site.",
    ),
    ("Copia um texto com o nome, a descrição e o link do app para mandar a um amigo.", "Copies a text with the app's name, description and link to send to a friend."),
    ("Cria um Gist secreto na sua conta (só quem tiver o link vê) e copia o link.", "Creates a secret Gist in your account (only people with the link can see it) and copies the link."),
    ("Criar link exige entrar com o GitHub; importar de um link funciona sem conta.", "Creating a link requires signing in with GitHub; importing from a link works without an account."),
    ("Crie em github.com/settings/tokens (token clássico) marcando read:user e gist.", "Create it at github.com/settings/tokens (classic token) with read:user and gist checked."),
    ("Digite este código no GitHub:", "Enter this code on GitHub:"),
    ("Entrar com o GitHub", "Sign in with GitHub"),
    (
        "Entrar com o GitHub libera o compartilhamento por link e a central de bate-papo. A RRS pede só leitura do perfil e permissão de criar gists.",
        "Signing in with GitHub unlocks link sharing and the chat hub. RRS only asks to read your profile and to create gists.",
    ),
    ("Entrar com token", "Sign in with token"),
    (
        "Entre com o GitHub para ler as conversas aqui (a API de conversas do GitHub exige login).",
        "Sign in with GitHub to read the conversations here (GitHub's discussions API requires sign-in).",
    ),
    ("Esperando você autorizar no navegador...", "Waiting for you to authorize in the browser..."),
    ("Este repositório não usa o GitHub Discussions. As conversas dele ficam nas Issues.", "This repository does not use GitHub Discussions. Its conversations are in the Issues."),
    (
        "Ficam no banco local da RRS (texto puro). Com a conta do GitHub conectada, o token do GitHub abaixo não é necessário.",
        "They stay in the local RRS database (plain text). With the GitHub account connected, the GitHub token below is not needed.",
    ),
    ("Link copiado:", "Link copied:"),
    ("Link recebido de um amigo (gist.github.com/...)", "Link received from a friend (gist.github.com/...)"),
    ("Nenhuma conversa ainda. Que tal abrir a primeira?", "No conversations yet. How about starting the first one?"),
    ("O token fica no Gerenciador de Credenciais do Windows, não no banco da RRS.", "The token is kept in Windows Credential Manager, not in the RRS database."),
    ("Opção 1 — código no navegador (recomendado)", "Option 1 — code in the browser (recommended)"),
    ("Opção 2 — token pessoal", "Option 2 — personal token"),
    ("Pasta de dados:", "Data folder:"),
    ("Repositório da comunidade:", "Community repository:"),
    ("Sair da conta", "Sign out"),
    ("Salvar", "Save"),
    (
        "Só importa se a assinatura for de uma chave confiável, a versão não for mais antiga que a atual e a validade não tiver vencido. Confere uma vez por dia ao abrir.",
        "It only imports when the signature comes from a trusted key, the version is not older than the current one and it has not expired. Checks once a day on startup.",
    ),
    ("Token com os escopos read:user e gist", "Token with the read:user and gist scopes"),
    (
        "Usa o GitHub Discussions: as conversas de cada app ficam no repositório dele; a comunidade geral da RRS precisa de um repositório público com Discussions ligadas.",
        "Uses GitHub Discussions: each app's conversations live in its own repository; the general RRS community needs a public repository with Discussions turned on.",
    ),
    ("Você saiu da conta do GitHub (o token foi removido do Gerenciador de Credenciais).", "You signed out of GitHub (the token was removed from Credential Manager)."),
    ("respostas", "replies"),
    (
        "ℹ Modo anônimo (limite padrão do GitHub: 60 requisições/hora). Adicione um token em 'Chaves de API' para limite expandido.",
        "ℹ Anonymous mode (standard GitHub limit: 60 requests/hour). Add a token in 'API Keys' for expanded limit.",
    ),
    ("ℹ Sobre", "ℹ About"),
    ("← Voltar para a lista", "← Back to the list"),
    ("↩ Responder no GitHub ↗", "↩ Reply on GitHub ↗"),
    ("⏳ Carregando conversas...", "⏳ Loading conversations..."),
    ("⏳ Entrando...", "⏳ Signing in..."),
    ("⚙  Configurações", "⚙  Settings"),
    ("⚙ Abrir Configurações", "⚙ Open Settings"),
    ("⚙ Configurações", "⚙ Settings"),
    ("✏ Nova conversa no GitHub ↗", "✏ New conversation on GitHub ↗"),
    ("✔ Conectado", "✔ Connected"),
    ("✔ Repositório da comunidade salvo.", "✔ Community repository saved."),
    (
        "✔ Token do GitHub ativo (limite alto: até 5.000 requisições/hora)",
        "✔ Active GitHub token (high limit: up to 5,000 requests/hour)",
    ),
    ("🌍 Idioma", "🌍 Language"),
    ("🌐 Abrir github.com/login/device", "🌐 Open github.com/login/device"),
    ("🌐 Catálogo online assinado", "🌐 Signed online catalog"),
    ("🌐 Sincronização com o GitHub & Atualizações Diárias", "🌐 GitHub Synchronization & Daily Updates"),
    ("🏠 Comunidade RRS", "🏠 RRS Community"),
    ("👤 Conta do GitHub", "👤 GitHub account"),
    ("💬 Central de bate-papo", "💬 Chat hub"),
    ("💬 Conversas sobre este app", "💬 Conversations about this app"),
    ("💬 Sobre", "💬 About"),
    ("📋 Copiar código", "📋 Copy code"),
    ("📚 Biblioteca", "📚 Library"),
    ("📥 Importar do link", "📥 Import from link"),
    ("🔄 Atualizar", "🔄 Refresh"),
    ("🔄 Sincronizar Agora com o GitHub", "🔄 Sync with GitHub Now"),
    ("🔑 Chaves de API (opcionais)", "🔑 API keys (optional)"),
    ("🔗 Compartilhar", "🔗 Share"),
    ("🔗 Criar link da minha biblioteca", "🔗 Create a link to my library"),
    ("🔗 Texto do app copiado; cole na conversa com o seu amigo.", "🔗 App text copied; paste it in the chat with your friend."),
    (
        "Atualizar e sincronizar automaticamente todos os dias ao abrir a RRS",
        "Automatically update and synchronize daily when opening RRS",
    ),
    (
        "Busca atualizações de releases para seus apps instalados e descobre novos aplicativos populares em Rust",
        "Checks for release updates for your installed apps and discovers new popular Rust applications",
    ),
    ("Nunca realizada", "Never performed"),
    ("Última sincronização diária:", "Last daily synchronization:"),
    (
        "Verifica releases recentes dos apps instalados e do catálogo, descobre novos apps em alta no GitHub e atualiza o catálogo local sem travar o programa.",
        "Checks recent releases for installed apps and catalog, discovers trending apps on GitHub, and updates the local catalog without freezing the app.",
    ),
    // Estúdio Aprender Rust
    ("📖  Aprender & Programar", "📖  Learn & Code"),
    ("📖 Aprender & Programar em Rust", "📖 Learn & Code in Rust"),
    ("📖 Aprender & Programar em Rust — Estúdio do Iniciante", "📖 Learn & Code in Rust — Beginner Studio"),
    ("Aprenda Rust do zero com lições interativas, compile código direto na tela e crie seus primeiros programas.", "Learn Rust from scratch with interactive lessons, compile code directly on screen, and build your first programs."),
    ("📚 Escolha a Lição:", "📚 Choose Lesson:"),
    ("🔄 Restaurar Lição", "🔄 Reset Lesson"),
    ("Restaura o código original desta lição.", "Restores the original code for this lesson."),
    ("Código inicial da lição restaurado.", "Initial lesson code restored."),
    ("Exporta este código como um projeto Cargo completo com Cargo.toml e main.rs.", "Exports this code as a complete Cargo project with Cargo.toml and main.rs."),
    ("Projeto Cargo criado em:", "Cargo project created in:"),
    ("Erro ao exportar projeto:", "Error exporting project:"),
    ("💡 Ocultar Dicas", "💡 Hide Tips"),
    ("💡 Guia Rápido", "💡 Quick Guide"),
    ("🎯 Desafio Prático:", "🎯 Practical Challenge:"),
    ("💡 Guia Rápido do Rustáceo", "💡 Rustacean Quick Guide"),
    ("💻 Editor de Código Rust:", "💻 Rust Code Editor:"),
    ("⏳ Compilando...", "⏳ Compiling..."),
    ("▶ Executar Código", "▶ Run Code"),
    ("📟 Saída do Terminal & Compilador:", "📟 Terminal & Compiler Output:"),
    ("✔ Sucesso", "✔ Success"),
    ("❌ Erro", "❌ Error"),
    ("Clique em '▶ Executar Código' para compilar e testar este programa.", "Click '▶ Run Code' to compile and test this program."),
    ("✔ Código Rust compilado e executado com sucesso!", "✔ Rust code compiled and executed successfully!"),
    ("O compilador rustc reportou erros no código.", "The rustc compiler reported errors in the code."),
    // Sincronização de Lojas & Aprenda Intermediário
    ("Loja:", "Store:"),
    ("Nenhum jogo encontrado nas lojas instaladas no PC.", "No games found in the stores installed on this PC."),
    ("Nível:", "Level:"),
    ("Sincroniza todos os seus jogos da Steam, Epic Games, GOG, Xbox, EA App, Ubisoft, Battle.net e Riot Games.", "Synchronizes all your games from Steam, Epic Games, GOG, Xbox, EA App, Ubisoft, Battle.net and Riot Games."),
    ("Sincronizando todas as lojas de games do PC...", "Synchronizing all PC game stores..."),
    ("Todas", "All"),
    ("Todos (30)", "All (30)"),
    ("programas", "programs"),
    ("🎮 Sincronização de Lojas de Games", "🎮 Game Stores Synchronization"),
    ("🐣 Básico (1-10)", "🐣 Beginner (1-10)"),
    ("🔄 Sincronizar Lojas", "🔄 Sync Stores"),
    ("🔎 Sincronizar Lojas de Games", "🔎 Sync Game Stores"),
    ("🚀 Intermediário (11-20)", "🚀 Intermediate (11-20)"),
    // Biblioteca Rust (std & Crates) e Terminal & IDEs
    ("Abre a pasta atual do projeto no Visual Studio Code.", "Opens the current project folder in Visual Studio Code."),
    ("Abre a pasta atual no Windows Explorer.", "Opens the current folder in Windows Explorer."),
    ("Abre a pasta de trabalho no Windows Explorer", "Open working folder in Windows Explorer"),
    ("Abre o Windows Terminal ou PowerShell nativo na pasta de trabalho", "Open Windows Terminal or native PowerShell in working directory"),
    ("Abre o workspace atual no Google Antigravity.", "Opens the current workspace in Google Antigravity."),
    ("Ambiente 100% Rust", "100% Rust Environment"),
    ("Ambiente autônomo e nativo para programar, compilar, testar e executar projetos Rust diretamente na RRS.", "Autonomous and native environment to code, build, test, and run Rust projects directly in RRS."),
    ("Ao clicar em 'Abrir no VS Code' ou 'Abrir no Antigravity', a RRS passa o caminho da pasta de trabalho selecionada diretamente para o executável do editor com parâmetros seguros. Qualquer alteração feita nos arquivos é refletida imediatamente em ambos os ambientes sem conflitos.", "When clicking 'Open in VS Code' or 'Open in Antigravity', RRS passes the selected working directory directly to the editor executable with safe arguments. Any changes made to files are immediately reflected in both environments without conflicts."),
    ("Atalhos Cargo:", "Cargo Shortcuts:"),
    ("Buscar por módulo, tipo ou crate (ex: HashMap, Arc, Mutex, serde, tokio)...", "Search by module, type or crate (e.g., HashMap, Arc, Mutex, serde, tokio)..."),
    ("CLI com Argumentos", "CLI with Arguments"),
    ("Calculadora / Funções", "Calculator / Functions"),
    ("Carrega este código no Estúdio de Aprendizado e compila na hora.", "Loads this code into the Learn Studio and compiles it on the fly."),
    ("Categoria:", "Category:"),
    ("Comando concluído", "Command finished"),
    ("Comando falhou", "Command failed"),
    ("Comando preparado no terminal:", "Command ready in terminal:"),
    ("Compila e executa este código imediatamente com o compilador rustc em segundo plano.", "Compiles and runs this code immediately with the rustc compiler in the background."),
    ("Concorrência / Threads", "Concurrency / Threads"),
    ("Conecte seu projeto com editores externos instalados no computador (Visual Studio Code e Google Antigravity).", "Connect your project with external editors installed on your computer (Visual Studio Code and Google Antigravity)."),
    ("Código carregado no editor:", "Code loaded into editor:"),
    ("Código copiado para a área de transferência.", "Code copied to clipboard."),
    ("Código do template carregado no editor.", "Template code loaded into editor."),
    ("Dependência Cargo.toml:", "Cargo.toml Dependency:"),
    ("Dependência copiada para a área de transferência.", "Dependency copied to clipboard."),
    ("Digite um comando (ex: cargo build, cargo add serde, rustc --version)...", "Enter a command (e.g., cargo build, cargo add serde, rustc --version)..."),
    ("Documentação & Exemplos", "Documentation & Examples"),
    ("Encontrados", "Found"),
    ("Espelho de IDEs", "IDEs Mirror"),
    ("Exemplo de código copiado!", "Code example copied!"),
    ("Instala a extensão oficial de autocompletar e conferência de tipos no VS Code.", "Installs the official autocomplete and type-checking extension in VS Code."),
    ("Leitura & JSON / Serde", "Reading & JSON / Serde"),
    ("Logs do terminal copiados.", "Terminal logs copied."),
    ("Nenhum código executado ainda. Clique em '▶ Executar Código' acima para compilar e rodar.", "No code executed yet. Click '▶ Run Code' above to compile and run."),
    ("Olá Mundo", "Hello World"),
    ("Populares:", "Popular:"),
    ("Principais Tipos & Métodos:", "Key Types & Methods:"),
    ("Referência completa da Standard Library e dos principais pacotes para desenvolvimento em Rust com exemplos executáveis.", "Complete reference of the Standard Library and essential packages for Rust development with executable examples."),
    ("Servidor HTTP / Tokio", "HTTP Server / Tokio"),
    ("Templates Rápidos:", "Quick Templates:"),
    ("Terminal pronto. Digite um comando abaixo ou use os atalhos rápidos do Cargo.", "Terminal ready. Enter a command below or use the Cargo quick shortcuts."),
    ("módulos e crates", "modules and crates"),
    ("nome da crate (ex: serde, tokio, rand)", "crate name (e.g. serde, tokio, rand)"),
    ("▶ Executar", "▶ Run"),
    ("▶ Testar no Editor", "▶ Test in Editor"),
    ("● Pronto", "● Ready"),
    ("⏳ Compilando e Executando...", "⏳ Compiling and Running..."),
    ("⏳ Executando...", "⏳ Running..."),
    ("⚡  Terminal & IDE Rust (Dedicado)", "⚡  Rust Terminal & Dedicated IDE"),
    ("⚡ Console & Terminal", "⚡ Console & Terminal"),
    ("⚡ Terminal & IDE Dedicada do Rust", "⚡ Dedicated Rust Terminal & IDE"),
    ("⚙ Instalar rust-analyzer no VS Code", "⚙ Install rust-analyzer in VS Code"),
    ("⚛ Abrir no Antigravity", "⚛ Open in Antigravity"),
    ("💡 Como Funciona o Espelhamento de Editores:", "💡 How Editor Mirroring Works:"),
    ("🌐 Docs ↗", "🌐 Docs ↗"),
    ("💻 Editor & IDE", "💻 Editor & IDE"),
    ("💻 Editor de Código Rust (IDE):", "💻 Rust Code Editor (IDE):"),
    ("💻 Exemplo de Código Interativo:", "💻 Interactive Code Example:"),
    ("💻 Terminal Nativo", "💻 Native Terminal"),
    ("📁 Abrir Explorer", "📁 Open Explorer"),
    ("📁 Abrir Pasta no Explorer", "📁 Open Folder in Explorer"),
    ("📂 Pasta de Trabalho do Terminal:", "📂 Terminal Working Directory:"),
    ("📂 Pasta de Trabalho do Workspace:", "📂 Workspace Working Directory:"),
    ("📋 Copiar", "📋 Copy"),
    ("📋 Copiar Logs", "📋 Copy Logs"),
    ("📋 Saída da Execução:", "📋 Execution Output:"),
    ("📦 Projetos & Ferramentas", "📦 Projects & Tools"),
    ("📎 Adicionar Dependências (cargo add):", "📎 Add Dependencies (cargo add):"),
    ("➕ Adicionar", "➕ Add"),
    ("📚  Biblioteca Rust (std & Crates)", "📚  Rust Library (std & Crates)"),
    ("📚 Biblioteca Rust — Standard Library (`std`) & Crates", "📚 Rust Library — Standard Library (`std`) & Crates"),
    ("🖥️  Espelho de IDEs (VS Code / Antigravity)", "🖥️  IDE Mirror (VS Code / Antigravity)"),
    ("🖥️ Espelho de Programas & IDEs de Codificação", "🖥️ Coding Programs & IDEs Mirror"),
    ("🔄 Resetar Pasta", "🔄 Reset Folder"),
    ("🚀 Programas de Codificação Detectados:", "🚀 Detected Coding Editors:"),
    ("🟦 Abrir no VS Code", "🟦 Open in VS Code"),
    ("🧹 Limpar", "🧹 Clear"),
    ("🧹 Limpar Saída", "🧹 Clear Output"),
    // Temas e Cores (Antigravity, Cyberpunk Neon, etc.)
    ("Cor de Destaque (Acentos & Realces):", "Accent Color (Highlights & Accents):"),
    ("Cor de destaque aplicada:", "Accent color applied:"),
    ("Tema Visual:", "Visual Theme:"),
    ("Tema aplicado:", "Theme applied:"),
    ("🎨 Aparência, Temas & Cores", "🎨 Appearance, Themes & Colors"),
    ("🦀 Escuro Clássico (Rust Dark)", "🦀 Dark Classic (Rust Dark)"),
    ("🌌 Antigravity (Deep Space)", "🌌 Antigravity (Deep Space)"),
    ("⚡ Cyberpunk 2077 (Neon High-Tech)", "⚡ Cyberpunk 2077 (Neon High-Tech)"),
    ("🟢 Matrix Terminal (Phosphor)", "🟢 Matrix Terminal (Phosphor)"),
    ("🔮 Dracula Synthwave (Violeta)", "🔮 Dracula Synthwave (Violet)"),
    ("☀️ Claro (Clean Light)", "☀️ Clean Light"),
    ("Visual dark grafite clássico com os acentos oficiais em tom ferrugem de Rust.", "Classic dark graphite look with official Rust rust-toned accents."),
    ("Inspirado no Google Antigravity: azul cósmico profundo com acabamento futurista.", "Inspired by Google Antigravity: deep cosmic blue with a futuristic finish."),
    ("Estilo Cyberpunk Neon: preto absoluto, ciano elétrico, magenta vibrante e contornos brilhantes.", "Cyberpunk Neon style: pitch black, electric cyan, vibrant magenta and glowing outlines."),
    ("Visual de terminal retrô: preto fosco com fósforo verde neon e código puro.", "Retro terminal look: matte black with phosphor neon green and pure code."),
    ("Tons elegantes de violeta noturno, lilás e rosa neon no estilo synthwave.", "Elegant tones of night violet, lilac and neon pink in synthwave style."),
    ("Tema claro, limpo e de alto contraste para ambientes com muita luz.", "Clean, high-contrast light theme for bright environments."),
    ("🦀 Laranja Rust (Oficial)", "🦀 Rust Orange (Official)"),
    ("💎 Ciano Neon (Antigravity)", "💎 Neon Cyan (Antigravity)"),
    ("💖 Magenta Cyberpunk", "💖 Cyberpunk Magenta"),
    ("❇️ Verde Matrix", "❇️ Matrix Green"),
    ("⚡ Azul Elétrico", "⚡ Electric Blue"),
    ("👑 Dourado Âmbar", "👑 Golden Amber"),
    ("🔮 Roxo Neon", "🔮 Neon Purple"),

    // Livro Oficial de Rust, Biblioteca expandida e Terminal Studio
    ("Abre a tradução colaborativa da comunidade brasileira oficial.", "Opens the official Brazilian community collaborative translation."),
    ("Abre a versão oficial no site doc.rust-lang.org.", "Opens the official version at doc.rust-lang.org."),
    ("Controle de Pacing de Renderização e Consumo de Recursos:", "Rendering Pacing and Resource Consumption Control:"),
    ("Escrito por Steve Klabnik e Carol Nichols, com contribuições de toda a comunidade Rust. O guia definitivo e oficial para aprender todos os conceitos da linguagem.", "Written by Steve Klabnik and Carol Nichols, with contributions from the Rust community. The definitive, official guide to learning all Rust concepts."),
    ("Expressão Rust (ex: 2 + 2 * 10)", "Rust Expression (e.g. 2 + 2 * 10)"),
    ("Modo de desempenho alterado para:", "Performance mode changed to:"),
    ("Página oficial completa em formato contínuo: no navegador, pressione Ctrl+P para salvar como PDF offline.", "Full official single-page format: in your browser, press Ctrl+P to save as an offline PDF."),
    ("capítulos", "chapters"),
    ("nome_do_projeto", "project_name"),
    ("rustc não detectado", "rustc not detected"),
    ("Índice de Capítulos do Livro", "Book Chapter Index"),
    ("▶ Avaliar", "▶ Evaluate"),
    ("⚡ Perfil de Desempenho & Taxa de Quadros (FPS)", "⚡ Performance Profile & Frame Rate (FPS)"),
    ("⚡ Scratchpad REPL (Avaliador de Expressões):", "⚡ Scratchpad REPL (Expression Evaluator):"),
    ("➕ Criar", "➕ Create"),
    ("🇧🇷 Ler Online em Português (PT-BR) ↗", "🇧🇷 Read Online in Portuguese (PT-BR) ↗"),
    ("🇧🇷 PT-BR ↗", "🇧🇷 PT-BR ↗"),
    ("🇺🇸 EN ↗", "🇺🇸 EN ↗"),
    ("🇺🇸 Ler Oficial em Inglês (Web) ↗", "🇺🇸 Read Official in English (Web) ↗"),
    ("💡 Dica de Leitura Offline: Clique no botão 'Versão para Impressão & Salvar PDF' acima e utilize 'Salvar como PDF' (Ctrl+P) no seu navegador para ter o livro completo no seu computador!", "💡 Offline Reading Tip: Click 'Print & Save PDF Version' above and use 'Save as PDF' (Ctrl+P) in your browser to save the complete book offline!"),
    ("📄 Versão para Impressão & Salvar PDF ↗", "📄 Print & Save PDF Version ↗"),
    ("📖 O Livro Oficial de Rust (PDF & Web)", "📖 The Official Rust Book (PDF & Web)"),
    ("📖 O Livro da Linguagem Rust (The Official Rust Book)", "📖 The Rust Programming Language (The Official Rust Book)"),
    ("📚 Módulos & Crates (80+)", "📚 Modules & Crates (80+)"),
    ("📦 Novo Projeto Cargo:", "📦 New Cargo Project:"),
    ("🦀 Toolchain Rust do Sistema:", "🦀 System Rust Toolchain:"),

    // Modos de Desempenho (PerformanceMode)
    ("🍃 Modo Eco (Economia)", "🍃 Eco Mode (Power Saving)"),
    ("⚖️ Modo Normal (Equilibrado)", "⚖️ Normal Mode (Balanced)"),
    ("🚀 Modo Performance (Máximo)", "🚀 Performance Mode (Maximum)"),
    ("🍃 Eco", "🍃 Eco"),
    ("⚖️ Normal", "⚖️ Normal"),
    ("🚀 Performance", "🚀 Performance"),

    // Formatação de Código (rustfmt) e Badges de Atualização
    ("✨ Formatar (rustfmt)", "✨ Format (rustfmt)"),
    ("Formata e indenta o código Rust seguindo os padrões oficiais com o rustfmt.", "Formats and indents Rust code according to official standards using rustfmt."),
    ("Código formatado com sucesso via rustfmt.", "Code successfully formatted with rustfmt."),
    ("Falha ao formatar", "Failed to format"),
    ("Nova Versão Disponível!", "New Version Available!"),
    ("Versão no seu PC:", "Version on your PC:"),
    ("Última versão lançada:", "Latest release:"),

    // Métricas da Biblioteca, Changelog e Diagnóstico de Dependências
    ("Mais Jogados", "Most Played"),
    ("⏱ Tempo Total em Uso:", "⏱ Total Time in Use:"),
    ("📦 Total no PC:", "📦 Total on PC:"),
    ("segundos", "seconds"),
    ("apps", "apps"),
    ("🦀 Feito em Rust:", "🦀 Made in Rust:"),
    ("🏆 Mais Jogado:", "🏆 Most Played:"),
    ("Filtrar Biblioteca:", "Filter Library:"),
    ("⬆ Com Atualização", "⬆ With Update"),
    ("🎮 Jogos & Ports", "🎮 Games & Ports"),
    ("📋 Ver Notas da Versão (Changelog) ↗", "📋 View Release Notes (Changelog) ↗"),
    ("Abrir notas desta versão no GitHub ↗", "Open this version's release notes on GitHub ↗"),
    ("Diagnóstico de Dependências:", "Dependency Diagnostics:"),
    ("🌳 Árvore de Dependências (cargo tree)", "🌳 Dependency Tree (cargo tree)"),
    ("🔄 Atualizar Dependências (cargo update)", "🔄 Update Dependencies (cargo update)"),

    // Lições Avançadas e Novos Templates na IDE
    ("🔥 Avançado (21-30)", "🔥 Advanced (21-30)"),
    ("Próxima ▶", "Next ▶"),
    ("Busca Binária", "Binary Search"),
    ("Árvore Binária", "Binary Tree"),
    ("Regex / Validação", "Regex / Validation"),
    ("Hash SHA-256", "SHA-256 Hash"),
    ("Web API / Axum", "Web API / Axum"),
    ("Barra de Progresso", "Progress Bar"),

    // Ampliação do Editor e IDE Rust
    ("📊 Mostrar Saída", "📊 Show Output"),
    ("Exibe o painel de saída e logs de compilação.", "Shows the output panel and compilation logs."),
    ("🖥️ Maximizar Editor", "🖥️ Maximize Editor"),
    ("Expande a área do editor de código ocupando toda a tela.", "Expands the code editor area to occupy the full screen."),
    ("▼ Ocultar", "▼ Hide"),
    ("Oculta este painel de saída e maximiza o editor.", "Hides this output panel and maximizes the editor."),
    // Terminal completo e ferramentas portáteis
    ("🖥 Terminal da RRS", "🖥 RRS Terminal"),
    ("⛔ Parar", "⛔ Stop"),
    ("Fim da entrada", "End of input"),
    ("Avisa ao programa que não vai chegar mais texto (como Ctrl+Z no Windows)", "Tells the program no more text is coming (like Ctrl+Z on Windows)"),
    ("PowerShell do Windows (opcional)", "Windows PowerShell (optional)"),
    ("Abre o PowerShell do computador aqui dentro, para quem precisar dele", "Opens the computer's PowerShell in here, for those who need it"),
    ("Terminal próprio da RRS: não usa PowerShell nem cmd. Comandos básicos (cd, ls, cat, mkdir, cp, mv) são da RRS; cargo, git e rustc rodam direto. Digite ajuda.", "RRS's own terminal: no PowerShell or cmd. Basic commands (cd, ls, cat, mkdir, cp, mv) are built into RRS; cargo, git and rustc run directly. Type ajuda (help)."),
    ("digite um comando e Enter (ajuda mostra a lista)", "type a command and press Enter (ajuda lists them)"),
    ("texto para o programa que está rodando (Enter envia)", "text for the running program (Enter sends)"),
    ("⬅ Voltar ao terminal da RRS", "⬅ Back to the RRS terminal"),
    ("🧰 Ferramentas", "🧰 Tools"),
    ("Clique no terminal e digite. O Rust e o Git portáteis da RRS já estão no PATH desta janela. Para fechar, digite exit.", "Click the terminal and type. RRS portable Rust and Git are already on this window's PATH. To close it, type exit."),
    ("Não foi possível abrir o terminal:", "Could not open the terminal:"),
    ("🔁 Tentar de novo", "🔁 Try again"),
    ("O terminal foi encerrado.", "The terminal was closed."),
    ("🔁 Abrir um terminal novo", "🔁 Open a new terminal"),
    ("⏳ Começando...", "⏳ Starting..."),
    ("⏳ Removendo...", "⏳ Removing..."),
    ("Rust portátil removido", "Portable Rust removed"),
    ("Git portátil removido", "Portable Git removed"),
    ("🧰 Ferramentas portáteis da RRS", "🧰 RRS portable tools"),
    ("Baixadas uma vez para a pasta abaixo, conferidas por SHA-256 e sem mexer no PATH do Windows. O terminal completo, os atalhos do console e o avaliador da RRS passam a usar estas versões.", "Downloaded once to the folder below, checked by SHA-256, without touching the Windows PATH. The full terminal, the console shortcuts and the RRS evaluator use these versions."),
    ("⏳ Conferindo as ferramentas...", "⏳ Checking the tools..."),
    ("Pasta:", "Folder:"),
    ("Remover da pasta da RRS (dá para baixar de novo depois):", "Remove from the RRS folder (you can download it again later):"),
    ("Confirmar remoção", "Confirm removal"),
    ("Depois de instalar, feche o terminal completo (exit) e abra um novo para ele enxergar as ferramentas.", "After installing, close the full terminal (exit) and open a new one so it sees the tools."),
    ("Abre o terminal próprio da RRS, na pasta de trabalho", "Opens RRS's own terminal in the working folder"),
    ("não instalado", "not installed"),
    ("cargo, rustc, rustup, clippy e rustfmt (cerca de 1 GB). Não precisa de Visual Studio. Crates que compilam código C no build.rs precisam de gcc, que não vem junto.", "cargo, rustc, rustup, clippy and rustfmt (about 1 GB). No Visual Studio needed. Crates that compile C code in build.rs need gcc, which is not included."),
    ("⬇ Instalar Rust", "⬇ Install Rust"),
    ("🔄 Atualizar Rust", "🔄 Update Rust"),
    ("🗑 Remover", "🗑 Remove"),
    ("Versão mínima oficial do Git for Windows (cerca de 90 MB), baixada da última release no GitHub.", "Official minimal Git for Windows (about 90 MB), downloaded from the latest GitHub release."),
    ("⬇ Instalar Git", "⬇ Install Git"),
    ("🔄 Atualizar Git", "🔄 Update Git"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Textos literais passados para `tr(self.lang, "...")`, `tr(lang, "...")` ou `self.tr("...")`,
    /// inclusive quando o texto começa na linha seguinte.
    fn tr_calls(src: &str) -> Vec<String> {
        let mut out = Vec::new();
        for prefix in ["tr(self.lang,", "tr(lang,", "self.tr(", "gui.tr("] {
            out.extend(literals_after(src, prefix));
        }
        out
    }

    fn literals_after(src: &str, prefix: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = src;
        while let Some(i) = rest.find(prefix) {
            let after_prefix = rest[i + prefix.len()..].trim_start();
            let Some(after) = after_prefix.strip_prefix('"') else {
                rest = &rest[i + prefix.len()..];
                continue;
            };
            let mut text = String::new();
            let mut escaped = false;
            let mut end = after.len();
            for (idx, c) in after.char_indices() {
                if escaped {
                    text.push(match c {
                        'n' => '\n',
                        other => other,
                    });
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    end = idx + 1;
                    break;
                } else {
                    text.push(c);
                }
            }
            out.push(text);
            rest = &after[end..];
        }
        out
    }

    fn sources() -> Vec<&'static str> {
        vec![
            include_str!("gui.rs"),
            include_str!("gui/extras.rs"),
            include_str!("gui/phase3.rs"),
            include_str!("gui/settings.rs"),
            include_str!("gui/social.rs"),
            include_str!("gui/learn.rs"),
            include_str!("gui/rust_lib.rs"),
            include_str!("gui/terminal_studio.rs"),
            include_str!("gui/terminal_pty.rs"),
            include_str!("theme.rs"),
            include_str!("performance.rs"),
        ]
    }

    #[test]
    fn todo_texto_traduzivel_tem_ingles() {
        let mut missing: Vec<String> = sources()
            .iter()
            .flat_map(|s| tr_calls(s))
            .filter(|t| !TABLE.iter().any(|(k, _)| k == t))
            .collect();
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "sem tradução: {missing:#?}");
    }

    #[test]
    fn tabela_sem_repeticao_nem_sobra() {
        // Também vale texto que chega ao `tr` por variável (títulos de seção, coleções, selos)
        let all: String = sources().concat();
        let mut unused = Vec::new();
        for (i, (k, en)) in TABLE.iter().enumerate() {
            assert!(!en.trim().is_empty(), "tradução vazia para {k:?}");
            assert!(!TABLE[..i].iter().any(|(k2, _)| k2 == k), "repetida: {k:?}");
            let literal = format!("\"{}\"", k.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n"));
            if !all.contains(&literal) {
                unused.push(*k);
            }
        }
        assert!(unused.is_empty(), "entradas sem uso no código: {unused:#?}");
    }

    #[test]
    fn troca_de_idioma() {
        assert_eq!(Lang::from_setting(Some("EN")), Lang::En);
        assert_eq!(Lang::from_setting(Some("pt")), Lang::Pt);
        assert_eq!(Lang::from_setting(None), Lang::Pt);
        assert_eq!(tr(Lang::Pt, "qualquer texto"), "qualquer texto");
        assert_eq!(tr(Lang::En, "texto sem tradução"), "texto sem tradução");
    }
}
