//! O servidor MCP de verdade, falando JSON-RPC pela entrada e saida padrao, como uma IA faria.
//! Cada chamada espera a resposta antes da proxima: o servidor atende em paralelo.
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

struct Mcp { child: Child, stdin: ChildStdin, lines: mpsc::Receiver<String>, id: u64 }

impl Mcp {
    fn open(root: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_forja")).arg("-p").arg(root).arg("mcp")
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().expect("nao abriu forja mcp");
        let stdin = child.stdin.take().unwrap();
        let out: ChildStdout = child.stdout.take().unwrap();
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || for l in BufReader::new(out).lines().map_while(Result::ok) { if tx.send(l).is_err() { break; } });
        let mut m = Mcp { child, stdin, lines, id: 0 };
        let init = m.request("initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "forja-teste", "version": "0"}}));
        assert!(init["result"]["serverInfo"].is_object(), "initialize falhou: {init}");
        m.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        m
    }
    fn send(&mut self, v: Value) { writeln!(self.stdin, "{v}").unwrap(); self.stdin.flush().unwrap(); }
    fn request(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        let id = self.id;
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let l = self.lines.recv_timeout(Duration::from_secs(60)).unwrap_or_else(|_| panic!("sem resposta para {method} em 60 s"));
            let Ok(v) = serde_json::from_str::<Value>(&l) else { panic!("saida que nao e JSON-RPC: {l}") };
            if v["id"] == id { return v; }
        }
    }
    /// Chama uma ferramenta. Devolve (deu erro?, texto).
    fn call(&mut self, tool: &str, args: Value) -> (bool, String) {
        let r = self.request("tools/call", json!({"name": tool, "arguments": args}));
        assert!(r["error"].is_null(), "{tool}: erro de protocolo: {r}");
        let text = r["result"]["content"].as_array().into_iter().flatten().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n");
        (r["result"]["isError"] == true, text)
    }
    fn ok(&mut self, tool: &str, args: Value) -> Value {
        let (err, text) = self.call(tool, args.clone());
        assert!(!err, "{tool} {args} falhou: {text}");
        serde_json::from_str(&text).unwrap_or(Value::String(text))
    }
    fn fails(&mut self, tool: &str, args: Value, needle: &str) {
        let (err, text) = self.call(tool, args.clone());
        assert!(err, "{tool} {args} deveria falhar, mas devolveu: {text}");
        assert!(text.contains(needle), "{tool} {args}: a mensagem deveria citar '{needle}': {text}");
    }
}
impl Drop for Mcp { fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); } }

struct Tmp(PathBuf);
impl Tmp {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("forja-mcp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Tmp(p.canonicalize().unwrap())
    }
}
impl Drop for Tmp { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

fn ids(summary: &Value) -> Vec<String> { summary["objects"].as_array().into_iter().flatten().filter_map(|o| o["id"].as_str().map(String::from)).collect() }

#[test]
fn ferramentas_listadas() {
    let t = Tmp::new("lista");
    let mut m = Mcp::open(&t.0);
    let r = m.request("tools/list", json!({}));
    let names: Vec<&str> = r["result"]["tools"].as_array().expect("sem lista de ferramentas").iter().filter_map(|t| t["name"].as_str()).collect();
    for n in ["guide", "project_create", "project_info", "scene_get", "scene_edit", "script_write", "history", "undo", "validate", "run", "build", "animation", "model_sculpt"] {
        assert!(names.contains(&n), "falta a ferramenta {n}: {names:?}");
    }
    for t in r["result"]["tools"].as_array().unwrap() {
        assert!(t["description"].as_str().is_some_and(|d| !d.is_empty()), "ferramenta sem descricao: {t}");
        assert!(t["inputSchema"].is_object(), "ferramenta sem esquema: {t}");
    }
}

#[test]
fn guia() {
    let t = Tmp::new("guia");
    let mut m = Mcp::open(&t.0);
    let overview = m.ok("guide", json!({"topic": "overview"}));
    assert!(overview.as_str().is_some_and(|s| s.len() > 200), "overview vazio");
    let mesh = m.ok("guide", json!({"topic": "mesh"}));
    assert!(mesh.is_object(), "esquema do componente mesh: {mesh}");
    // O guia de shaders inteiro, nao so o esquema do componente.
    let sh = m.ok("guide", json!({"topic": "shader"}));
    assert!(sh["doc"].as_str().is_some_and(|d| d.contains("fn surface(s: Surface, p: Params)") && d.contains("@param") && d.contains("shadergraph.json")), "{sh}");
    assert!(sh["component"]["properties"]["path"].is_object() && sh["graph_blocks"].as_str().is_some_and(|b| b.contains("sample_texture(")), "{sh}");
    assert!(sh["examples"]["wgsl"].as_array().is_some_and(|e| !e.is_empty()));
    assert!(overview.as_str().is_some_and(|s| s.contains("guide('shader')")));
    m.fails("guide", json!({"topic": "nao_existe"}), "does not exist");
}

#[test]
fn projeto_fica_dentro_da_raiz() {
    let t = Tmp::new("raiz");
    let mut m = Mcp::open(&t.0);

    let info = m.ok("project_create", json!({"project": "sub/novo", "name": "Teste", "bundle_id": "com.teste.jogo"}));
    assert_eq!(info["project"]["name"], "Teste", "{info}");
    assert!(t.0.join("sub/novo/forja.json").is_file(), "o projeto nao foi criado dentro da raiz");
    assert!(t.0.join("sub/novo/scenes/main.scene.json").is_file());

    // Caminho absoluto dentro da raiz e aceito.
    let abs = t.0.join("sub/novo");
    m.ok("project_info", json!({"project": abs}));

    // Fora da raiz: nada e lido nem criado.
    let fora = t.0.parent().unwrap().to_path_buf();
    m.fails("project_info", json!({"project": fora}), "invalid path");
    m.fails("project_info", json!({"project": "/Users"}), "invalid path");
    m.fails("project_info", json!({"project": "../fora"}), "invalid path");
    m.fails("project_info", json!({"project": "sub/../../fora"}), "invalid path");
    let vizinho = t.0.parent().unwrap().join(format!("forja-mcp-vizinho-{}", std::process::id()));
    m.fails("project_create", json!({"project": vizinho, "name": "X", "bundle_id": "com.x.y"}), "invalid path");
    assert!(!vizinho.exists(), "project_create escreveu fora da raiz: {}", vizinho.display());

    m.fails("project_create", json!({"project": "outro", "name": "X", "bundle_id": "Com.X"}), "bundle_id");
    m.fails("project_create", json!({"project": "sub/novo", "name": "X", "bundle_id": "com.x.y"}), "already a project");
}

#[test]
fn prefab_tool() {
    let t = Tmp::new("prefab");
    let mut m = Mcp::open(&t.0);
    m.ok("project_create", json!({"name": "Test", "bundle_id": "com.test.game"}));
    m.ok("scene_edit", json!({"scene": "main", "upsert": [{"id": "caixa", "components": {"mesh": {"shape": "box"}}}]}));
    // The box becomes a file and gets a second instance.
    let r = m.ok("prefab", json!({"action": "create", "scene": "main", "id": "caixa", "name": "box"}));
    assert_eq!(r["files_written"], json!(["prefabs/box.prefab.json"]), "{r}");
    m.ok("prefab", json!({"action": "place", "scene": "main", "id": "caixa2", "name": "box", "position": [3, 0, 0]}));
    assert_eq!(m.ok("prefab", json!({"action": "list"}))["prefabs"][0]["used_in"], json!([{"in": "scenes/main", "copies": 2}]));
    m.fails("prefab", json!({"action": "open", "name": "nothing"}), "not found");
}

#[test]
fn model_sculpt_tool() {
    let t = Tmp::new("sculpt");
    let mut m = Mcp::open(&t.0);
    m.ok("project_create", json!({"name": "Test", "bundle_id": "com.test.game"}));
    assert!(m.ok("guide", json!({"topic": "sculpt"})).as_str().is_some_and(|g| g.contains("@param") && g.contains("bevel(")));

    let text = "width = 2  # @param 1..3 Width\nbody = box(width, 1, 1, z0=0) | mat(\"wood\", color=(0.5, 0.3, 0.1))\n";
    let r = m.ok("model_sculpt", json!({"action": "write", "name": "crate", "source": text}));
    assert_eq!((&r["model"], &r["parts"][0]["size"][0], &r["params"][0]["name"]), (&json!("models/crate.glb"), &json!(2.0), &json!("width")), "{r}");
    let glb = t.0.join("models/crate.glb");
    let first = std::fs::read(&glb).unwrap();

    let r = m.ok("model_sculpt", json!({"action": "set", "name": "models/crate.glb", "values": {"width": 2.5}}));
    assert_eq!(r["parts"][0]["size"][0], json!(2.5), "{r}");
    assert_ne!(std::fs::read(&glb).unwrap(), first);

    // Undo gives back the text and the model; undoing the creation takes the model away.
    m.ok("undo", json!({"seq": r["history"]}));
    assert_eq!(std::fs::read(&glb).unwrap(), first);
    assert_eq!(m.ok("model_sculpt", json!({"action": "get", "name": "crate"}))["text"], text);

    // An error changes nothing.
    m.fails("model_sculpt", json!({"action": "write", "name": "crate", "source": "body = box(1,"}), "Nothing was saved");
    m.fails("model_sculpt", json!({"action": "set", "name": "crate", "values": {"width": 9}}), "goes from 1 to 3");
    m.fails("model_sculpt", json!({"action": "write", "name": "../x", "source": text}), "invalid name");
    assert_eq!(std::fs::read(&glb).unwrap(), first);
    assert_eq!(m.ok("model_sculpt", json!({"action": "list"}))["models"].as_array().unwrap().len(), 1);

    // Undoing the creation takes the model and its text away.
    let r = m.ok("model_sculpt", json!({"action": "write", "name": "props/stool", "source": text}));
    let stool = t.0.join("models/props/stool.glb");
    assert!(stool.is_file());
    m.ok("undo", json!({"seq": r["history"]}));
    assert!(!stool.exists() && !t.0.join("models/props/stool.sculta").exists());

    // Renaming the model keeps its text with it.
    m.ok("file_rename", json!({"path": "models/crate.glb", "to": "chest"}));
    assert!(t.0.join("models/chest.sculta").is_file() && !t.0.join("models/crate.sculta").exists());
}

#[test]
fn animation_tool() {
    let t = Tmp::new("animation");
    let mut m = Mcp::open(&t.0);
    m.ok("project_create", json!({"name": "Test", "bundle_id": "com.test.game"}));
    let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/animation/models");
    std::fs::create_dir_all(t.0.join("models")).unwrap();
    for f in ["figure.glb", "figure_tall.glb"] { std::fs::copy(models.join(f), t.0.join("models").join(f)).unwrap(); }
    m.ok("scene_edit", json!({"scene": "main", "upsert": [{"id": "figure", "components": {"model": {"path": "models/figure_tall.glb"}}},
        {"id": "gate", "position": [2, 1, 0], "components": {"mesh": {"shape": "box"}}}, {"id": "handle", "parent": "gate", "components": {"mesh": {"shape": "box"}}}]}));

    let parts = m.ok("animation", json!({"action": "inspect", "model": "models/figure.glb"}));
    assert!(parts["parts"].as_array().unwrap().iter().any(|p| p["part"] == "shin_left" && p["points"] == json!([0.0, -1.0, 0.0])), "{parts}");
    assert!(m.ok("animation", json!({"action": "library"})).to_string().contains("walk"));

    // A walk from the library, on the object, ready to play.
    let r = m.ok("animation", json!({"action": "create", "scene": "main", "object": "figure", "name": "walk", "from": "walk", "play": true}));
    assert_eq!(r["file"], "animations/walk.glb");
    assert!(r["ground_speed"].as_f64().unwrap() > 0.5 && r["warnings"].is_null() && r["skipped"].is_null(), "{r}");
    assert_eq!(forja_core::glb::animations(&t.0.join("animations/walk.glb")).unwrap(), ["walk"]);
    let o = &m.ok("scene_get", json!({"scene": "main", "ids": ["figure"]}))[0];
    assert_eq!((&o["components"]["model"]["animation"], &o["components"]["model"]["animations_from"]), (&json!("walk"), &json!(["animations/walk.glb"])));
    assert!(m.ok("project_info", json!({}))["files"].to_string().contains("animations/walk.glb"));

    // Changed by hand from the one that exists; the old file goes to the trash.
    let r = m.ok("animation", json!({"action": "create", "model": "models/figure.glb", "name": "walk", "from": "walk", "seconds": 2,
        "tracks": [{"part": "Head", "field": "turn", "keys": [{"time": 0, "value": [0, 40, 0]}]}]}));
    assert!(r["old_in_trash"].is_string(), "{r}");
    let g = m.ok("animation", json!({"action": "get", "name": "walk"}));
    assert_eq!((g["seconds"].as_f64(), g["loop"].as_bool()), (Some(2.0), Some(true)));
    assert_eq!(g["tracks"].as_array().unwrap().iter().filter(|t| t["part"] == "head" || t["part"] == "Head").count(), 1, "{g}");

    // An object without a model: the movement goes in the timelines, counted from where it is.
    m.ok("animation", json!({"action": "create", "scene": "main", "object": "gate", "name": "open", "seconds": 1, "tracks": [
        {"part": "", "field": "move", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 1, "value": [0, 2, 0]}]},
        {"part": "handle", "field": "turn", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 0.3, "value": [0, 0, 90]}]}]}));
    let o = m.ok("scene_get", json!({"scene": "main", "ids": ["gate", "handle"]}));
    assert_eq!(o[0]["components"]["timeline"]["tracks"][0]["keys"][1]["value"], json!([2.0, 3.0, 0.0]), "{o}");
    assert_eq!(o[1]["components"]["timeline"]["tracks"][0]["field"], "rotation");

    let k = json!([{"time": 0, "value": [0, 0, 0]}]);
    m.fails("animation", json!({"action": "create", "model": "models/figure.glb", "name": "x", "seconds": 1, "tracks": [{"part": "tail", "field": "turn", "keys": k}]}), "no part 'tail'");
    m.fails("animation", json!({"action": "create", "model": "models/figure.glb", "name": "../x", "from": "walk"}), "invalid name");
    m.fails("animation", json!({"action": "create", "scene": "main", "object": "gate", "name": "x", "from": "walk"}), "from is for models");
    m.fails("animation", json!({"action": "dance"}), "Use inspect");
}

#[test]
fn editar_desfazer_e_validar() {
    let t = Tmp::new("edicao");
    let mut m = Mcp::open(&t.0);
    m.ok("project_create", json!({"name": "Teste", "bundle_id": "com.teste.jogo"}));

    let r = m.ok("scene_edit", json!({"scene": "main", "upsert": [{"id": "caixa", "position": [0, 2, 0], "components": {"mesh": {"shape": "box"}}}]}));
    assert_eq!(r["created"], json!(["caixa"]), "{r}");
    let seq = r["history"].as_u64().unwrap_or_else(|| panic!("scene_edit sem numero no historico: {r}"));
    assert!(ids(&m.ok("scene_get", json!({"scene": "main"}))).contains(&"caixa".into()));

    // Tudo ou nada: um item ruim e nada muda.
    m.fails("scene_edit", json!({"scene": "main", "upsert": [{"id": "boa"}, {"id": "ruim", "components": {"mesh": {"shap": "box"}}}]}), "shap");
    let objs = ids(&m.ok("scene_get", json!({"scene": "main"})));
    assert!(!objs.contains(&"boa".into()), "a edicao parcial entrou: {objs:?}");

    // A validacao devolve o problema com o conserto.
    let r = m.ok("scene_edit", json!({"scene": "main", "upsert": [{"id": "caixa", "scale": [0, 1, 1]}]}));
    assert!(r["issues"].as_array().is_some_and(|i| i.iter().any(|i| i["code"] == "bad_scale" && i["fix"].is_string())), "{r}");
    let seq2 = r["history"].as_u64().expect("sem historico");
    let v = m.ok("validate", json!({}));
    assert_eq!(v["ok"], false, "{v}");

    // Desfaz da mais nova para a mais antiga.
    let h = m.ok("history", json!({}));
    assert!(h.to_string().contains(&seq.to_string()), "historico sem a mudanca {seq}: {h}");
    m.ok("undo", json!({"seq": seq2}));
    assert_eq!(m.ok("validate", json!({}))["ok"], true);
    m.ok("undo", json!({"seq": seq}));
    let objs = ids(&m.ok("scene_get", json!({"scene": "main"})));
    assert!(!objs.contains(&"caixa".into()), "undo nao tirou a caixa: {objs:?}");
}

#[test]
fn scripts() {
    let t = Tmp::new("scripts");
    let mut m = Mcp::open(&t.0);
    m.ok("project_create", json!({"name": "Teste", "bundle_id": "com.teste.jogo"}));
    let r = m.ok("script_write", json!({"path": "scripts/bom.rhai", "source": "fn on_update(dt) { let x = 1; }"}));
    assert_eq!(r["ok"], true, "{r}");
    let r = m.ok("script_write", json!({"path": "scripts/ruim.rhai", "source": "fn on_update(dt) {\n  let x = ;\n}"}));
    assert_eq!(r["ok"], false, "{r}");
    assert!(r["error"].as_str().is_some_and(|e| e.contains("line 2")), "o erro precisa da linha: {r}");
    m.fails("script_write", json!({"path": "scripts/a.txt", "source": ""}), ".rhai");
    m.fails("script_write", json!({"path": "../fora.rhai", "source": ""}), "invalid path");
    assert!(!t.0.parent().unwrap().join("fora.rhai").exists());
}

/// Estilos de tela pela IA: lista biblioteca e temas, usa pelo nome no scene_edit (copia para styles/ so na
/// primeira vez, com a imagem e os temas), recusa nome errado com sugestao e mostra o formato no guide.
#[test]
fn estilos_de_tela() {
    let t = Tmp::new("estilos");
    let mut m = Mcp::open(&t.0);
    m.ok("project_create", json!({"name": "Meu Jogo", "bundle_id": "com.teste.estilos"}));
    let l = m.ok("style_list", json!({}));
    let names: Vec<&str> = l["styles"].as_array().unwrap().iter().filter_map(|s| s["name"].as_str()).collect();
    for n in ["button_primary", "button_framed", "panel", "bar", "badge", "text_field", "tab"] { assert!(names.contains(&n), "falta {n}: {names:?}"); }
    assert_eq!(l["start_theme"], "light", "{l}");
    m.ok("scene_edit", json!({"scene": "main", "upsert": [{"id": "jogar", "components": {"button": {"action": "jogar", "label": "Jogar", "style": "button_framed"}}}]}));
    for f in ["styles/button_framed.style.json", "styles/images/button_frame.png", "styles/light.theme.json", "styles/dark.theme.json"] { assert!(t.0.join(f).is_file(), "nao copiou {f}"); }
    let l = m.ok("style_list", json!({}));
    assert!(l["styles"].as_array().unwrap().iter().any(|s| s["name"] == "button_framed" && s["in_project"] == true), "a copia do projeto aparece: {l}");
    m.fails("scene_edit", json!({"scene": "main", "upsert": [{"id": "sair", "components": {"button": {"action": "sair", "style": "buton_danger"}}}]}), "did you mean 'button_danger'");
    let g = m.ok("guide", json!({"topic": "styles"}));
    assert!(g["style_file"]["properties"]["pressed"].is_object(), "guide styles sem o formato: {g}");
    let v = m.ok("validate", json!({"scene": "main"}));
    assert!(!v.to_string().contains("unknown_style"), "{v}");
}
