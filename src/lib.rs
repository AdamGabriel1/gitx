//! Atalhos sobre o comando `git`. As funções de análise recebem a saída do git
//! como texto, então podem ser testadas sem repositório.

use std::process::Command;

/// Executa `git` com os argumentos dados no diretório atual e devolve a saída.
pub fn git(args: &[&str]) -> Result<String, String> {
    git_em(std::path::Path::new("."), args)
}

/// Executa `git` dentro de `dir`.
pub fn git_em(dir: &std::path::Path, args: &[&str]) -> Result<String, String> {
    let saida = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .map_err(|e| format!("não foi possível executar git: {e}"))?;
    if !saida.status.success() {
        return Err(String::from_utf8_lossy(&saida.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&saida.stdout).to_string())
}

#[derive(Debug, Default, PartialEq)]
pub struct Estado {
    pub branch: String,
    pub staged: usize,
    pub modificados: usize,
    pub nao_rastreados: usize,
}

/// Interpreta a saída de `git status --porcelain=v1 -b`.
pub fn analisar_status(saida: &str) -> Estado {
    let mut e = Estado::default();
    for linha in saida.lines() {
        if let Some(resto) = linha.strip_prefix("## ") {
            let nome = resto.split("...").next().unwrap_or(resto);
            // Repositório sem commits: o git escreve "No commits yet on <branch>".
            e.branch = nome
                .trim_start_matches("No commits yet on ")
                .trim_start_matches("No branch yet on ")
                .to_string();
            continue;
        }
        let mut cs = linha.chars();
        let x = cs.next().unwrap_or(' ');
        let y = cs.next().unwrap_or(' ');
        match (x, y) {
            ('?', '?') => e.nao_rastreados += 1,
            _ => {
                if x != ' ' && x != '?' {
                    e.staged += 1;
                }
                if y != ' ' && y != '?' {
                    e.modificados += 1;
                }
            }
        }
    }
    e
}

#[derive(Debug, PartialEq)]
pub struct Commit {
    pub hash: String,
    pub autor: String,
    pub quando: String,
    pub assunto: String,
}

/// Interpreta a saída de `git log --format=%h%x1f%an%x1f%ar%x1f%s`.
pub fn analisar_log(saida: &str) -> Vec<Commit> {
    saida
        .lines()
        .filter_map(|l| {
            let mut p = l.split('\x1f');
            Some(Commit {
                hash: p.next()?.to_string(),
                autor: p.next()?.to_string(),
                quando: p.next()?.to_string(),
                assunto: p.next()?.to_string(),
            })
        })
        .collect()
}

#[derive(Debug, PartialEq)]
pub struct Ramo {
    pub nome: String,
    pub atual: bool,
    pub quando: String,
}

/// Interpreta a saída de `git branch` com campos separados por TAB (git branch não aceita %x).
pub fn analisar_branches(saida: &str) -> Vec<Ramo> {
    saida
        .lines()
        .filter_map(|l| {
            let mut p = l.split('\t');
            let marca = p.next()?;
            Some(Ramo {
                atual: marca.trim() == "*",
                nome: p.next()?.to_string(),
                quando: p.next()?.to_string(),
            })
        })
        .collect()
}

pub fn mostrar_status() -> Result<String, String> {
    let e = analisar_status(&git(&["status", "--porcelain=v1", "-b"])?);
    Ok(format!(
        "branch: {}\nstaged: {}  modificados: {}  não rastreados: {}",
        e.branch, e.staged, e.modificados, e.nao_rastreados
    ))
}

/// Commits recentes de `dir`, já analisados.
pub fn commits_em(dir: &std::path::Path, n: usize) -> Result<Vec<Commit>, String> {
    let n_str = n.to_string();
    let saida = git_em(dir, &["log", "-n", &n_str, "--format=%h%x1f%an%x1f%ar%x1f%s"])?;
    Ok(analisar_log(&saida))
}

/// Ramos de `dir`, já analisados.
pub fn ramos_em(dir: &std::path::Path) -> Result<Vec<Ramo>, String> {
    let saida = git_em(dir, &["branch", "--format=%(HEAD)\t%(refname:short)\t%(committerdate:relative)"])?;
    Ok(analisar_branches(&saida))
}

pub fn mostrar_log(n: usize) -> Result<String, String> {
    let n_str = n.to_string();
    let saida = git(&["log", "-n", &n_str, "--format=%h%x1f%an%x1f%ar%x1f%s"])?;
    let linhas: Vec<String> = analisar_log(&saida)
        .iter()
        .map(|c| format!("{}  {:<14} {:<16} {}", c.hash, c.autor, c.quando, c.assunto))
        .collect();
    Ok(linhas.join("\n"))
}

pub fn mostrar_branches() -> Result<String, String> {
    let saida = git(&["branch", "--format=%(HEAD)\t%(refname:short)\t%(committerdate:relative)"])?;
    Ok(analisar_branches(&saida)
        .iter()
        .map(|r| format!("{} {:<24} {}", if r.atual { "*" } else { " " }, r.nome, r.quando))
        .collect::<Vec<_>>()
        .join("\n"))
}

/// Busca as mudanças remotas e atualiza a branch atual somente se for fast-forward.
pub fn sincronizar() -> Result<String, String> {
    git(&["fetch", "--prune"])?;
    let saida = git(&["pull", "--ff-only"])?;
    Ok(saida.trim().to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn status_conta_arquivos() {
        let saida = "## main...origin/main [ahead 1]\nM  src/a.rs\n M src/b.rs\nMM c.rs\n?? novo.txt\n";
        let e = analisar_status(saida);
        assert_eq!(e.branch, "main");
        assert_eq!(e.staged, 2);
        assert_eq!(e.modificados, 2);
        assert_eq!(e.nao_rastreados, 1);
    }

    #[test]
    fn status_repositorio_novo() {
        let e = analisar_status("## No commits yet on main\n?? a.txt\n");
        assert_eq!(e.branch, "main");
        assert_eq!(e.nao_rastreados, 1);
        let e = analisar_status("## No branch yet on main\n");
        assert_eq!(e.branch, "main");
    }

    #[test]
    fn log_com_separador() {
        let saida = "a1b2c3\x1fAna\x1f2 dias atrás\x1fcorrige bug\n";
        let c = analisar_log(saida);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].assunto, "corrige bug");
    }

    #[test]
    fn branches_marca_a_atual() {
        let saida = "*\tmain\t3 hours ago\n \tfeature/x\tyesterday\n";
        let r = analisar_branches(saida);
        assert!(r[0].atual);
        assert!(!r[1].atual);
        assert_eq!(r[1].nome, "feature/x");
    }
}
