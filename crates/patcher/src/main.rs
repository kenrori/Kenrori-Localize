use localize_patcher::{archive, create, install, remove, repair, Patch, Result};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

fn ask(msg: &str) -> Result<String> {
    println!("{msg}");
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line.trim().trim_matches('"').to_owned())
}
fn run(mut args: Vec<String>) -> Result<()> {
    println!("Kenrori Localize Patcher");
    if args.is_empty() {
        let action = match ask("Đóng game. Chọn 1 để cài hoặc cập nhật, 2 để sửa, 3 để gỡ.")?
            .as_str()
        {
            "1" => "install",
            "2" => "repair",
            "3" => "remove",
            _ => return Err("Đã hủy.".into()),
        };
        args.push(action.into());
        args.push(ask("Nhập thư mục gốc đã quét của bản game đã sao lưu.")?);
    }
    match args.as_slice(){
 [op,root,action,files @ ..] if op=="unity-plugins"=>{
    let path=Path::new(root);
    if action!="status"{localize_patcher::unity::plugins(path,action,&files.iter().map(PathBuf::from).collect::<Vec<_>>())?;}
    println!("{}",serde_json::to_string(&localize_patcher::unity::status(path)?)?);
 }
 [op,db,id,version,notes,zip,flag,options @ ..] if op=="pack" && flag=="--rights"=>{
 if !cfg!(all(windows,target_arch="x86_64")){return Err("Hãy đóng gói bằng Patcher Windows x64.".into());}
 let path=Path::new(db);
 if !path.is_file()||path.is_symlink(){return Err("Không tìm thấy thư viện.".into());}
 let store=localize_store::Store::open(path)?;
 let project=store.project(id.parse()?)?;
 let mut p=create(&project,version,notes,true)?;
 match options{
 []=>{},
 [option,path] if option=="--font"=>{
 let file=Path::new(path);
 if file.is_symlink()||!file.is_file()||file.metadata()?.len()>16*1024*1024{return Err("Font không hợp lệ.".into());}
 p=p.with_font(&fs::read(file)?)?;
 },
 _=>return Err("Dùng --font <TTF-hoặc-OTF> sau --rights.".into())
 }
 archive(Path::new(zip),&p,&fs::read(env::current_exe()?)?)?;
 println!("Đã tạo ZIP thử nghiệm · {} · {}",p.version,p.build);
 }
 [op,root] if op=="remove"=>remove(Path::new(root))?,
 [op,root] if op=="repair"=>repair(Path::new(root))?,
 [op,root,rest @ ..] if op=="install" && rest.len()<=1=>{
 let path=match rest.first(){Some(s)=>PathBuf::from(s),None=>env::current_exe()?.with_file_name("patch.json")};
 if !path.is_file()||path.is_symlink()||path.metadata()?.len()>128*1024*1024{return Err("Kiểm tra lại patch.json.".into());}
 let p:Patch=serde_json::from_slice(&fs::read(path)?)?;
 p.validate()?;
 println!("{} · {} · {}",p.engine,p.version,p.build);let missing=install(Path::new(root),&p)?;
 if missing>0{println!("{missing} câu không có chỗ tương ứng trong ngôn ngữ đang thay. Game giữ chữ của nó ở đó.");}
 }
 _=>return Err("Dùng install <game> [patch.json], repair <game>, remove <game> hoặc pack <db> <UUID> <phiên-bản> <ghi-chú> <tệp.zip> --rights [--font font.ttf]".into())
 }
    println!("Hoàn tất. Đã kiểm tra dữ liệu.");
    Ok(())
}
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let interactive = args.is_empty();
    let result = run(args);
    if let Err(e) = &result {
        eprintln!("Kenrori Localize Patcher · {e}");
    }
    if interactive {
        let _ = ask("Nhấn Enter để đóng.");
    }
    if result.is_err() {
        std::process::exit(1);
    }
}
