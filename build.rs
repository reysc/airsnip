// SPDX-License-Identifier: GPL-3.0-only
//! 构建脚本：嵌入 Windows manifest 与图标资源。
//! release 构建声明 highestAvailable（管理员账户自动提权、标准用户普通权限），
//! dev 构建不提权（见 ADR 0003 / 0048）。

fn main() {
    let profile = std::env::var("PROFILE").unwrap_or_default();
    let rc = if profile == "release" { "app.rc" } else { "app.dev.rc" };
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=app.dev.rc");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=app.dev.manifest");
    // 图标资源也要 watch：否则只换 app.ico 时 cargo 不会重跑 build.rs，图标不生效
    println!("cargo:rerun-if-changed=assets/icons/app.ico");
    // 资源编译失败必须硬失败：此前静默吞错，交叉编译环境缺 llvm-rc/windres 时
    // 产出的 exe 没有 .rsrc 段（托盘图标空白、manifest 一并丢失）还照常发布。
    embed_resource::compile(rc, embed_resource::NONE)
        .manifest_required()
        .expect("嵌入 manifest/图标资源失败：检查 rc 编译器（llvm-rc/windres）是否在 PATH");
}
