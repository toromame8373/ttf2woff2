use std::env;
use std::fs;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};

fn pause() {
    println!("\nEnterキーで終了します...");
    let mut line = String::new();
    let _ = io::stdin().lock().read_line(&mut line);
}

fn output_path(input: &Path) -> PathBuf {
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    let dir = input.parent().unwrap_or_else(|| Path::new("."));
    let first = dir.join(format!("{stem}.woff2"));
    if !first.exists() {
        return first;
    }
    for n in 1.. {
        let candidate = dir.join(format!("{stem} ({n}).woff2"));
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!()
}

fn convert(path: &Path) -> Result<PathBuf, String> {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if ext != "ttf" && ext != "otf" {
        return Err(format!("スキップ: .ttf / .otf ではありません ({})", path.display()));
    }
    let data = fs::read(path).map_err(|e| format!("読み込み失敗 {}: {e}", path.display()))?;
    if data.len() < 4 {
        return Err(format!("スキップ: ファイルが小さすぎます ({})", path.display()));
    }
    match &data[0..4] {
        [0, 1, 0, 0] | b"OTTO" | b"true" | b"typ1" => {}
        b"ttcf" => {
            return Err(format!(
                "スキップ: TTC (フォントコレクション) は未対応です ({})",
                path.display()
            ))
        }
        _ => {
            return Err(format!(
                "スキップ: フォント形式を認識できません ({})",
                path.display()
            ))
        }
    }
    let woff2 = ttf2woff2::encode(&data, ttf2woff2::BrotliQuality::default())
        .map_err(|e| format!("変換失敗 {}: {e}", path.display()))?;
    let out = output_path(path);
    fs::write(&out, &woff2).map_err(|e| format!("書き込み失敗 {}: {e}", out.display()))?;
    println!(
        "OK: {} -> {} ({} -> {} bytes)",
        path.display(),
        out.display(),
        data.len(),
        woff2.len()
    );
    Ok(out)
}

fn main() {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    if args.is_empty() {
        println!("ttf2woff2 - TTF/OTF を WOFF2 に変換します");
        println!();
        println!("使い方: .ttf / .otf ファイルをこのアイコンにドラッグ＆ドロップしてください。");
        println!("複数ファイルの同時ドロップに対応しています。");
        println!("出力は元ファイルと同じフォルダに同名.woff2 です。");
        println!("既存の.woff2がある場合は上書きせず、連番 (1), (2)... を付けます。");
        pause();
        return;
    }
    let mut ok = 0usize;
    let mut ng = 0usize;
    for path in &args {
        match convert(path) {
            Ok(_) => ok += 1,
            Err(msg) => {
                eprintln!("{msg}");
                ng += 1;
            }
        }
    }
    println!("\n完了: 成功 {ok} 件 / スキップ・失敗 {ng} 件");
    pause();
}
