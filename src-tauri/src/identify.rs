//! Turns a raw process into something a person recognises.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A development server. Closes on the first click.
    Dev,
    /// A database or similar service. Asks for a second click.
    Service,
    /// Any other program. Asks for a second click.
    App,
    /// Docker or WSL forwarding a port. Closing it would take down all of it.
    Container,
    /// Part of Windows. Never closed.
    System,
}

/// Looked up in the command line, first match wins.
const FRAMEWORKS: [(&str, &str); 27] = [
    ("/next/dist/", "Next.js"),
    ("node_modules/nuxt/", "Nuxt"),
    ("node_modules/@nuxt/", "Nuxt"),
    ("node_modules/astro/", "Astro"),
    ("node_modules/@remix-run/", "Remix"),
    ("node_modules/@react-router/", "React Router"),
    ("node_modules/storybook/", "Storybook"),
    ("node_modules/@angular/", "Angular"),
    ("node_modules/react-scripts/", "Create React App"),
    ("node_modules/gatsby/", "Gatsby"),
    ("node_modules/expo/", "Expo"),
    ("node_modules/react-native/", "React Native"),
    ("node_modules/@nestjs/", "NestJS"),
    ("node_modules/vite/", "Vite"),
    ("node_modules/webpack", "webpack"),
    ("node_modules/parcel/", "Parcel"),
    ("node_modules/wrangler/", "Wrangler"),
    ("manage.py runserver", "Django"),
    ("uvicorn", "Uvicorn"),
    ("fastapi", "FastAPI"),
    ("flask", "Flask"),
    ("streamlit", "Streamlit"),
    ("jupyter", "Jupyter"),
    ("http.server", "Python file server"),
    ("rails", "Rails"),
    ("artisan serve", "Laravel"),
    ("spring-boot", "Spring Boot"),
];

const RUNTIMES: [(&str, &str); 11] = [
    ("node", "Node.js"),
    ("bun", "Bun"),
    ("deno", "Deno"),
    ("python", "Python"),
    ("pythonw", "Python"),
    ("ruby", "Ruby"),
    ("php", "PHP"),
    ("java", "Java"),
    ("dotnet", ".NET"),
    ("workerd", "Cloudflare Workers"),
    ("hugo", "Hugo"),
];

const SERVICES: [(&str, &str); 9] = [
    ("postgres", "PostgreSQL"),
    ("mongod", "MongoDB"),
    ("mysqld", "MySQL"),
    ("mariadbd", "MariaDB"),
    ("redis-server", "Redis"),
    ("sqlservr", "SQL Server"),
    ("ollama", "Ollama"),
    ("nginx", "nginx"),
    ("httpd", "Apache"),
];

const CONTAINERS: [(&str, &str); 5] = [
    ("com.docker.backend", "Docker"),
    ("docker-proxy", "Docker"),
    ("wslrelay", "WSL"),
    ("wslhost", "WSL"),
    ("vmmem", "WSL"),
];

/// Windows processes whose path can't be read without administrator rights.
const WINDOWS: [&str; 12] = [
    "system", "registry", "svchost", "lsass", "lsaiso", "services", "wininit", "winlogon", "csrss",
    "smss", "spoolsv", "unknown",
];

/// Ships inside the Windows folder, but runs people's own scripts.
const SHELLS: [&str; 2] = ["powershell", "cmd"];

pub fn identify(pid: u32, process: &str, exe: &str, command: &str) -> (String, Kind) {
    let name = process.to_lowercase();
    let name = name.strip_suffix(".exe").unwrap_or(&name);
    let exe = exe.to_lowercase().replace('\\', "/");
    let command = command.to_lowercase().replace('\\', "/");
    let stem = process
        .strip_suffix(".exe")
        .or_else(|| process.strip_suffix(".EXE"))
        .unwrap_or(process);

    if let Some(label) = lookup(&CONTAINERS, name) {
        return (label, Kind::Container);
    }
    let in_windows = exe.get(1..).is_some_and(|p| p.starts_with(":/windows/"));
    if pid <= 4 || WINDOWS.contains(&name) || (in_windows && !SHELLS.contains(&name)) {
        return (stem.to_string(), Kind::System);
    }
    if let Some(label) = lookup(&SERVICES, name) {
        return (label, Kind::Service);
    }
    // "python3.12" and "php8" are still Python and PHP.
    let runtime = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    if let Some(label) = lookup(&RUNTIMES, runtime) {
        // Some desktop apps bundle their own Node.js. That isn't a dev server.
        if runtime == "node" && exe.contains("/program files") && !exe.contains("/nodejs/") {
            return (format!("{stem} (bundled with an app)"), Kind::App);
        }
        let framework = FRAMEWORKS
            .iter()
            .find(|(needle, _)| command.contains(needle));
        return (framework.map_or(label, |(_, l)| l.to_string()), Kind::Dev);
    }
    if let Some((_, label)) = FRAMEWORKS.iter().find(|(needle, _)| name == *needle) {
        return (label.to_string(), Kind::Dev);
    }
    if exe.contains("/target/debug/") || exe.contains("/target/release/") {
        return (format!("{stem} (Rust)"), Kind::Dev);
    }
    if exe.contains("/go-build") {
        return (format!("{stem} (Go)"), Kind::Dev);
    }
    (stem.to_string(), Kind::App)
}

fn lookup(table: &[(&str, &str)], name: &str) -> Option<String> {
    table
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, label)| label.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(process: &str, exe: &str, command: &str, label: &str, kind: Kind) {
        assert_eq!(
            identify(5000, process, exe, command),
            (label.to_string(), kind)
        );
    }

    #[test]
    fn recognises_dev_servers() {
        let node = r"C:\Program Files\nodejs\node.exe";
        check(
            "node.exe",
            node,
            r"node D:\shop\node_modules\next\dist\server\lib\start-server.js",
            "Next.js",
            Kind::Dev,
        );
        check(
            "node.exe",
            node,
            r"node D:\shop\node_modules\vite\bin\vite.js",
            "Vite",
            Kind::Dev,
        );
        check("node.exe", node, "node server.js", "Node.js", Kind::Dev);
        check(
            "python3.12.exe",
            r"C:\Python\python3.12.exe",
            "python manage.py runserver",
            "Django",
            Kind::Dev,
        );
        check(
            "uvicorn.exe",
            r"D:\api\.venv\Scripts\uvicorn.exe",
            "uvicorn main:app",
            "Uvicorn",
            Kind::Dev,
        );
        check(
            "api.exe",
            r"D:\api\target\debug\api.exe",
            "api",
            "api (Rust)",
            Kind::Dev,
        );
    }

    #[test]
    fn a_folder_name_is_not_a_framework() {
        check(
            "node.exe",
            r"C:\Program Files\nodejs\node.exe",
            r"node D:\my-vite-app\server.js",
            "Node.js",
            Kind::Dev,
        );
    }

    #[test]
    fn protects_windows_docker_and_wsl() {
        check("svchost.exe", "", "", "svchost", Kind::System);
        check(
            "whatever.exe",
            r"C:\Windows\System32\whatever.exe",
            "",
            "whatever",
            Kind::System,
        );
        check(
            "com.docker.backend.exe",
            r"C:\Program Files\Docker\com.docker.backend.exe",
            "",
            "Docker",
            Kind::Container,
        );
        check(
            "wslrelay.exe",
            r"C:\Windows\System32\wslrelay.exe",
            "",
            "WSL",
            Kind::Container,
        );
        assert_eq!(identify(4, "System", "", "").1, Kind::System);
    }

    #[test]
    fn other_programs_are_apps() {
        check("postgres.exe", "", "", "PostgreSQL", Kind::Service);
        check(
            "Discord.exe",
            r"C:\Users\me\AppData\Local\Discord\Discord.exe",
            "",
            "Discord",
            Kind::App,
        );
        check(
            "node.exe",
            r"C:\Program Files\Adobe\node.exe",
            "node x.js",
            "node (bundled with an app)",
            Kind::App,
        );
    }
}
