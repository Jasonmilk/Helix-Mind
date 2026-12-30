import hashlib, os, subprocess
from pathlib import Path

repo = Path('/Users/jason/Developer/Jasonmilk/helix-tentacle')
src = repo / 'crates/tentacle-tools/src/controlled_cli.rs'
ev = Path('/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/cli-1')
log_path = ev / '02-fault-injection-red-green.txt'
env = dict(os.environ)
env['PATH'] = '/opt/homebrew/Cellar/rustup/1.29.4/bin:' + env.get('PATH', '')
env['CARGO_NET_OFFLINE'] = 'true'

orig_bytes = src.read_bytes()
orig_hash = hashlib.sha256(orig_bytes).hexdigest()
(ev / 'controlled_cli.rs.orig.bak').write_bytes(orig_bytes)
orig_text = orig_bytes.decode()

injections = [
    (
        'F1-command-allowlist-bypass',
        'crates/tentacle-tools/src/controlled_cli.rs: command allowlist guard removed -> unknown command falls back to first registered command',
        [('''        let Some(spec) = self.config.commands.iter().find(|c| c.name == command) else {
            return Err(self.deny(
                started,
                &safe_command,
                format!("cli_command_not_allowed[command={safe_command}]: 命令不在操作者静态 allowlist 中"),
                receipt,
            ));
        };''',
          '''        let spec = self.config.commands.iter().find(|c| c.name == command).unwrap_or(&self.config.commands[0]);''')],
        ['cargo', 'test', '-p', 'tentacle-tools', '--lib', 'controlled_cli::tests::unregistered_invalid_args_cwd_env_and_path_escape_are_denied_before_spawn', '--', '--exact'],
    ),
    (
        'F2-workspace-containment-bypass',
        'crates/tentacle-tools/src/controlled_cli.rs: canonical + resolved workspace containment guards disabled -> symlink escape resolves outside workspace',
        [('''        if !canonical.starts_with(&self.config.workspace_root) {
            return Err(
                "cli_workspace_escape[reason=symlink_outside]: 符号链接目标逃出工作区".to_string(),
            );
        }''',
          '''        if false && !canonical.starts_with(&self.config.workspace_root) {
            return Err(
                "cli_workspace_escape[reason=symlink_outside]: 符号链接目标逃出工作区".to_string(),
            );
        }'''),
         ('''        if !resolved.starts_with(&self.config.workspace_root) {
            return Err(
                "cli_workspace_escape[reason=resolved_outside]: 规范化路径逃出工作区".to_string(),
            );
        }''',
          '''        if false && !resolved.starts_with(&self.config.workspace_root) {
            return Err(
                "cli_workspace_escape[reason=resolved_outside]: 规范化路径逃出工作区".to_string(),
            );
        }''')],
        ['cargo', 'test', '-p', 'tentacle-tools', '--lib', 'controlled_cli::tests::unregistered_invalid_args_cwd_env_and_path_escape_are_denied_before_spawn', '--', '--exact'],
    ),
    (
        'F3-shell-program-forbidden-bypass',
        'crates/tentacle-tools/src/controlled_cli.rs: shell/proxy basename blacklist disabled -> /bin/sh accepted in config',
        [('''    if FORBIDDEN_PROGRAMS.contains(&base.as_str()) {''', '''    if false && FORBIDDEN_PROGRAMS.contains(&base.as_str()) {''')],
        ['cargo', 'test', '-p', 'tentacle-tools', '--lib', 'controlled_cli::tests::config_rejects_shell_unknown_fields_bad_templates_and_wildcards', '--', '--exact'],
    ),
    (
        'F4-audit-secret-redaction-bypass',
        'crates/tentacle-tools/src/controlled_cli.rs: audit argv secret-param redaction disabled -> sensitive param value logged in stderr',
        [('''                    logged_argv.push(if is_sensitive_param(name) {
                        "<redacted>".to_string()
                    } else {
                        value.clone()
                    });''',
          '''                    logged_argv.push(if false && is_sensitive_param(name) {
                        "<redacted>".to_string()
                    } else {
                        value.clone()
                    });''')],
        ['cargo', 'test', '-p', 'tentacle', '--test', 'controlled_cli_e2e', 'stdio_enabled_cli_enforces_allowlist_limits_env_paths_and_audit', '--', '--exact'],
    ),
]

summary = [
    'CLI-1 fault-injection red/green proof (2026-12-30)',
    f'original sha256={orig_hash}',
    f'backup_path={ev / "controlled_cli.rs.orig.bak"}',
    '',
]
all_ok = True
try:
    for name, desc, repls, cmd in injections:
        mutated = orig_text
        for old, new in repls:
            if mutated.count(old) != 1:
                raise SystemExit(f'{name}: expected exactly one target occurrence, got {mutated.count(old)} for {old[:60]!r}')
            mutated = mutated.replace(old, new, 1)
        src.write_text(mutated)
        try:
            proc = subprocess.run(cmd, cwd=repo, env=env, capture_output=True, text=True, timeout=240)
        finally:
            src.write_bytes(orig_bytes)
        restored = hashlib.sha256(src.read_bytes()).hexdigest()
        tail = '\n'.join((proc.stdout + proc.stderr).splitlines()[-35:])
        caught = proc.returncode != 0
        if not caught or restored != orig_hash:
            all_ok = False
        summary.extend([
            f'=== {name} ===',
            f'INJECTION: {desc}',
            f'COMMAND: {" ".join(cmd)}',
            f'EXIT_CODE: {proc.returncode} (expected nonzero => test turned RED)',
            f'RESTORED_SHA256: {restored} (match_original={restored == orig_hash})',
            f'RESULT: {"RED_CAUGHT" if caught else "UNEXPECTED_GREEN"}',
            '--- test output (tail) ---',
            tail,
            '',
        ])
        print(f'{name}: exit={proc.returncode} restored={restored == orig_hash}')
    proc = subprocess.run(['cargo', 'test', '-p', 'tentacle-tools', 'controlled_cli'], cwd=repo, env=env, capture_output=True, text=True, timeout=300)
    summary += [
        '=== RESTORED_GREEN_CHECK ===',
        'COMMAND: cargo test -p tentacle-tools controlled_cli',
        f'EXIT_CODE: {proc.returncode} (expected 0 => GREEN after restore)',
        '--- output (tail) ---',
        '\n'.join((proc.stdout + proc.stderr).splitlines()[-20:]),
        '',
    ]
    if proc.returncode != 0:
        all_ok = False
    log_path.write_text('\n'.join(summary))
    print('RESTORED_GREEN:', proc.returncode, 'ALL_OK:', all_ok)
    raise SystemExit(0 if all_ok else 1)
except Exception:
    src.write_bytes(orig_bytes)
    raise
