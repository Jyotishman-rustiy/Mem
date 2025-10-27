
use std::process::Command;
use chrono::Utc;
use whoami;
use sys_info;


#[derive(Debug)]
struct SystemInfo {
    timestamp : String,
    user_name : String,
    active_window : Option<String>,
       memory_usage: Option<sys_info::MemInfo>,
}



fn active_window_status () -> Option<(String, u32)> {

   let title_out = Command::new("xdotool")

    .args(["getwindowfocus", "getwindowname"])
    .output()
    .ok()?;

    let title = String::from_utf8_lossy(&title_out.stdout).trim().to_string();


    let pid_out = Command::new("xdotool")
    .args(["getwindowfocus", "getwindowpid"])
    .output().ok()?;

    let pid_str = String::from_utf8_lossy(&pid_out.stdout).trim().to_string();
    let pid : u32 = pid_str.parse().ok()?;

    Some((title, pid))

}









fn main() {
    let mem_info = match sys_info::mem_info() {
        Ok(mem) => Some(mem),
        Err(_) => None,
    };

    let active_window = active_window_status()
        .map(|(title, _pid)| title); 

    let sys_info = SystemInfo {
        timestamp: Utc::now().to_rfc3339(),
        user_name: whoami::realname(),
        memory_usage: mem_info,
        active_window,
    };

    println!("Time: {}", sys_info.timestamp);
    println!("User: {}", sys_info.user_name);
    if let Some(mem) = sys_info.memory_usage {
        println!("Total memory: {} KB", mem.total);
        println!("Free memory: {} KB", mem.free);
    }

    if let Some(window) = &sys_info.active_window {
        println!("Active window: {}", window);
    } else {
        println!("Could not detect active window.");
    }
}
