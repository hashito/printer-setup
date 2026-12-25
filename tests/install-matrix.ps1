<#
  インストール・アップデートの状態マトリクスを自動で試す（docs/install-matrix.md）
  使い方: npm run test:install   （先に npm run build が要る）
          管理者のターミナルで打つと、出荷と同じ「全ユーザー（perMachine）」も試す
  - npm run build が作った NSIS スクリプトから、製品名を「… テスト」に変えて版ちがいのインストーラを作る
    → 本物の「プリンタかんたん接続」のインストールには触らない
  - 各ケースの前後で、テスト用の製品を消して「入っていない」状態にもどす
#>
param(
  [ValidateSet('auto', 'currentUser', 'perMachine')] [string] $Mode = 'auto',
  [string[]] $Only = @()
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Set-StrictMode -Version 2

$Root = Split-Path -Parent $PSScriptRoot
$NsisDir = Join-Path $Root 'src-tauri\target\release\nsis\x64'
$AppExe = Join-Path $Root 'src-tauri\target\release\printer-setup.exe'
$Work = Join-Path $Root 'src-tauri\target\install-matrix'
$MakeNsis = Join-Path $env:LOCALAPPDATA 'tauri\NSIS\makensis.exe'
$Product = 'プリンタかんたん接続 テスト'
$Publisher = '株式会社ハシトシステム'
$Versions = @{ old = '0.9.0'; new = '0.9.1'; newer = '0.9.2' }

foreach ($p in @($NsisDir, $AppExe, $MakeNsis)) {
  if (-not (Test-Path $p)) { throw "見つかりません: $p （先に npm run build を打ってください）" }
}
$IsAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
$Only = @($Only | ForEach-Object { $_ -split ',' } | Where-Object { $_ })  # -Only I-02,I-04
$Modes = switch ($Mode) {
  'auto' { if ($IsAdmin) { @('currentUser', 'perMachine') } else { @('currentUser') } }
  'perMachine' { if (-not $IsAdmin) { throw 'perMachine は管理者のターミナルで打ってください' }; @('perMachine') }
  default { @('currentUser') }
}

New-Item -ItemType Directory -Force $Work | Out-Null
$Utf8Bom = New-Object System.Text.UTF8Encoding $true

# ---------- テスト用インストーラを作る ----------
# 旧版の EXE は末尾に目印を足して、上書きされたかを中身で見分けられるようにする（PE の末尾に足したデータは実行に影響しない）
# NSIS の File は元のファイル名で入れるので、名前は同じにしてフォルダを分ける
New-Item -ItemType Directory -Force (Join-Path $Work 'old-build') | Out-Null
$OldExe = Join-Path $Work 'old-build\printer-setup.exe'
[IO.File]::WriteAllBytes($OldExe, [IO.File]::ReadAllBytes($AppExe) + [Text.Encoding]::ASCII.GetBytes('INSTALL-MATRIX-OLD-BUILD'))
$Hash = @{
  new = (Get-FileHash $AppExe).Hash
  old = (Get-FileHash $OldExe).Hash
}

function Set-Define([string] $text, [string] $name, [string] $value) {
  $pattern = '(?m)^!define ' + [regex]::Escape($name) + ' ".*"(?=\r?$)'
  if ($text -notmatch $pattern) { throw "installer.nsi に !define $name がありません" }
  return [regex]::Replace($text, $pattern, ('!define {0} "{1}"' -f $name, $value.Replace('$', '$$')))
}

function New-TestInstaller([string] $mode, [string] $kind) {
  $dir = Join-Path $Work "src-$mode-$kind"
  if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
  Copy-Item -Recurse $NsisDir $dir
  $nsi = Join-Path $dir 'installer.nsi'
  $out = Join-Path $Work "setup-$mode-$kind.exe"
  $ver = $Versions[$kind]
  $t = [IO.File]::ReadAllText($nsi)
  $t = Set-Define $t 'PRODUCTNAME' $Product
  $t = Set-Define $t 'VERSION' $ver
  $t = Set-Define $t 'VERSIONWITHBUILD' "$ver.0"
  $t = Set-Define $t 'INSTALLMODE' $mode
  $t = Set-Define $t 'OUTFILE' $out
  $t = Set-Define $t 'MAINBINARYSRCPATH' $(if ($kind -eq 'old') { $OldExe } else { $AppExe })
  [IO.File]::WriteAllText($nsi, $t, $Utf8Bom)
  Push-Location $dir
  try {
    $log = & $MakeNsis /V1 /INPUTCHARSET UTF8 installer.nsi 2>&1
    if ($LASTEXITCODE -ne 0) { throw "makensis が失敗しました（$mode $kind）`n$($log -join "`n")" }
  } finally { Pop-Location }
  return $out
}

# ---------- 状態を読む・作る ----------
function Get-Ctx([string] $mode) {
  if ($mode -eq 'perMachine') {
    return @{
      Hive = 'HKLM:'; Dir = Join-Path $env:ProgramFiles $Product
      Menu = Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs'
    }
  }
  return @{
    Hive = 'HKCU:'; Dir = Join-Path $env:LOCALAPPDATA $Product
    Menu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
  }
}

function Get-State([hashtable] $ctx, [string] $dir = $null) {
  $key = "$($ctx.Hive)\Software\Microsoft\Windows\CurrentVersion\Uninstall\$Product"
  $reg = Get-ItemProperty -Path $key -ErrorAction SilentlyContinue
  if (-not $dir) {
    $dir = $ctx.Dir
    if ($reg -and $reg.PSObject.Properties['InstallLocation']) { $dir = $reg.InstallLocation.Trim('"') }
  }
  $exe = Join-Path $dir 'printer-setup.exe'
  $entries = @(Get-ChildItem "$($ctx.Hive)\Software\Microsoft\Windows\CurrentVersion\Uninstall" -ErrorAction SilentlyContinue |
      Where-Object { (Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue).DisplayName -eq $Product })
  return [pscustomobject]@{
    Registered = [bool]$reg
    Entries = $entries.Count
    Version = $(if ($reg) { $reg.DisplayVersion } else { $null })
    Publisher = $(if ($reg) { $reg.Publisher } else { $null })
    Dir = $dir
    ExeHash = $(if (Test-Path $exe) { (Get-FileHash $exe).Hash } else { $null })
    Uninstaller = Test-Path (Join-Path $dir 'uninstall.exe')
    Shortcut = Test-Path (Join-Path $ctx.Menu "$Product.lnk")
  }
}

function Invoke-Installer([string] $exe, [string[]] $argv) {
  $p = Start-Process -FilePath $exe -ArgumentList $argv -Wait -PassThru
  return $p.ExitCode
}

function Remove-TestProduct([hashtable] $ctx) {
  # このテストが入れた「… テスト」製品だけを消す（本物の製品は名前がちがうので触らない）
  Get-Process printer-setup -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($ctx.Dir) } | Stop-Process -Force
  foreach ($try in 1..2) {
    $s = Get-State $ctx
    if (-not $s.Registered -and -not (Test-Path $s.Dir)) { break }
    $un = Join-Path $s.Dir 'uninstall.exe'
    if (Test-Path $un) {
      # _?= を付けると、自分を一時フォルダへ写さずにその場で動くので、終わるまで待てる
      Start-Process -FilePath $un -ArgumentList @('/S', "_?=$($s.Dir)") -Wait | Out-Null
    }
    Remove-Item -Recurse -Force $s.Dir -ErrorAction SilentlyContinue
    Remove-Item -Force "$($ctx.Hive)\Software\Microsoft\Windows\CurrentVersion\Uninstall\$Product" -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force "$($ctx.Hive)\Software\$Publisher\$Product" -ErrorAction SilentlyContinue
    Remove-Item -Force (Join-Path $ctx.Menu "$Product.lnk") -ErrorAction SilentlyContinue
  }
  foreach ($d in @($ctx.Dir, $script:CustomDir)) { if ($d -and (Test-Path $d)) { Remove-Item -Recurse -Force $d -ErrorAction SilentlyContinue } }
  Remove-Item -Force (Join-Path ([Environment]::GetFolderPath('Desktop')) "$Product.lnk") -ErrorAction SilentlyContinue
  Remove-Item -Force (Join-Path ([Environment]::GetFolderPath('CommonDesktopDirectory')) "$Product.lnk") -ErrorAction SilentlyContinue
}

function Wait-Uninstalled([hashtable] $ctx, [string] $dir) {
  foreach ($i in 1..60) {
    $s = Get-State $ctx $dir
    if (-not $s.Registered -and -not $s.ExeHash -and -not $s.Uninstaller) { return $s }
    Start-Sleep -Milliseconds 500
  }
  return Get-State $ctx $dir
}

# ---------- 判定 ----------
$Results = New-Object System.Collections.ArrayList
function Check([string] $id, [string] $mode, [string] $what, [bool] $ok, [string] $detail = '') {
  [void]$Results.Add([pscustomobject]@{ Id = $id; Mode = $mode; Check = $what; Ok = $ok; Detail = $detail })
  $mark = if ($ok) { 'OK ' } else { 'NG ' }
  Write-Host ("  {0} {1}{2}" -f $mark, $what, $(if ($detail) { "（$detail）" } else { '' })) -ForegroundColor $(if ($ok) { 'Green' } else { 'Red' })
}

function Assert-Installed([string] $id, [string] $mode, $s, [string] $kind, [string] $dir) {
  Check $id $mode "登録の版が $($Versions[$kind])" ($s.Version -eq $Versions[$kind]) "実際: $($s.Version)"
  Check $id $mode '登録は 1 件だけ' ($s.Entries -eq 1) "実際: $($s.Entries) 件"
  Check $id $mode "発行元が $Publisher" ($s.Publisher -eq $Publisher) "実際: $($s.Publisher)"
  Check $id $mode "EXE の中身が $kind 版" ($s.ExeHash -eq $Hash[$kind]) $(if (-not $s.ExeHash) { 'EXE がない' } elseif ($s.ExeHash -eq $Hash.old) { '旧版のまま' } else { '' })
  Check $id $mode 'インストール先' ($s.Dir.TrimEnd('\') -eq $dir.TrimEnd('\')) "実際: $($s.Dir)"
  Check $id $mode 'uninstall.exe がある' $s.Uninstaller
}

# ---------- ケース ----------
$Cases = [ordered]@{
  'I-01' = @{ Name = '入っていない → 新版を /S'; Run = {
      param($ctx, $mode, $setup)
      $code = Invoke-Installer $setup.new @('/S')
      Check 'I-01' $mode '終了コード 0' ($code -eq 0) "実際: $code"
      $s = Get-State $ctx
      Assert-Installed 'I-01' $mode $s 'new' $ctx.Dir
      Check 'I-01' $mode 'スタートメニューにショートカット' $s.Shortcut
    }
  }
  'I-02' = @{ Name = '旧版 → 新版を /S（Store の更新）'; Run = {
      param($ctx, $mode, $setup)
      [void](Invoke-Installer $setup.old @('/S'))
      $before = Get-State $ctx
      Check 'I-02' $mode '（準備）旧版が入った' ($before.Version -eq $Versions.old -and $before.ExeHash -eq $Hash.old)
      $code = Invoke-Installer $setup.new @('/S')
      Check 'I-02' $mode '終了コード 0' ($code -eq 0) "実際: $code"
      Assert-Installed 'I-02' $mode (Get-State $ctx) 'new' $ctx.Dir
    }
  }
  'I-03' = @{ Name = '新版 → 同じ新版を /S（入れ直し）'; Run = {
      param($ctx, $mode, $setup)
      [void](Invoke-Installer $setup.new @('/S'))
      $code = Invoke-Installer $setup.new @('/S')
      Check 'I-03' $mode '終了コード 0' ($code -eq 0) "実際: $code"
      Assert-Installed 'I-03' $mode (Get-State $ctx) 'new' $ctx.Dir
    }
  }
  'I-04' = @{ Name = 'さらに新しい版 → 新版を /S（ダウングレード）'; Run = {
      param($ctx, $mode, $setup)
      [void](Invoke-Installer $setup.newer @('/S'))
      $before = Get-State $ctx
      Check 'I-04' $mode '（準備）さらに新しい版が入った' ($before.Version -eq $Versions.newer)
      $code = Invoke-Installer $setup.new @('/S')
      Check 'I-04' $mode '終了コードが 0 以外（断った）' ($code -ne 0) "実際: $code"
      $s = Get-State $ctx
      Check 'I-04' $mode "版は $($Versions.newer) のまま" ($s.Version -eq $Versions.newer) "実際: $($s.Version)"
      Check 'I-04' $mode 'EXE は変わらない' ($s.ExeHash -eq $before.ExeHash)
    }
  }
  'I-05' = @{ Name = '旧版が起動中 → 新版を /S'; Run = {
      param($ctx, $mode, $setup)
      [void](Invoke-Installer $setup.old @('/S'))
      $exe = Join-Path $ctx.Dir 'printer-setup.exe'
      $app = Start-Process -FilePath $exe -PassThru
      Start-Sleep -Seconds 3
      Check 'I-05' $mode '（準備）アプリが起動している' (-not $app.HasExited)
      $code = Invoke-Installer $setup.new @('/S')
      Check 'I-05' $mode '終了コード 0' ($code -eq 0) "実際: $code"
      $app.Refresh()
      Check 'I-05' $mode '古いアプリは閉じられた' $app.HasExited
      Assert-Installed 'I-05' $mode (Get-State $ctx) 'new' $ctx.Dir
    }
  }
  'I-06' = @{ Name = '旧版の EXE が消えている → 新版を /S'; Run = {
      param($ctx, $mode, $setup)
      [void](Invoke-Installer $setup.old @('/S'))
      Remove-Item -Force (Join-Path $ctx.Dir 'printer-setup.exe')
      Check 'I-06' $mode '（準備）EXE を消した' (-not (Get-State $ctx).ExeHash)
      $code = Invoke-Installer $setup.new @('/S')
      Check 'I-06' $mode '終了コード 0' ($code -eq 0) "実際: $code"
      Assert-Installed 'I-06' $mode (Get-State $ctx) 'new' $ctx.Dir
    }
  }
  'I-07' = @{ Name = '旧版をフォルダ指定で入れた → 新版を /S'; Run = {
      param($ctx, $mode, $setup)
      $script:CustomDir = Join-Path $(if ($mode -eq 'perMachine') { $env:ProgramFiles } else { $env:LOCALAPPDATA }) "$Product 指定先"
      # /D= は最後に、引用符なしで渡す決まり
      [void](Invoke-Installer $setup.old @('/S', "/D=$script:CustomDir"))
      Check 'I-07' $mode '（準備）指定フォルダに旧版が入った' ((Get-State $ctx $script:CustomDir).ExeHash -eq $Hash.old)
      $code = Invoke-Installer $setup.new @('/S')
      Check 'I-07' $mode '終了コード 0' ($code -eq 0) "実際: $code"
      $s = Get-State $ctx
      Assert-Installed 'I-07' $mode $s 'new' $script:CustomDir
      Check 'I-07' $mode '既定のフォルダには入っていない' (-not (Test-Path (Join-Path $ctx.Dir 'printer-setup.exe')))
    }
  }
  'I-08' = @{ Name = '旧版 → 新版を /S /UPDATE（Tauri の更新モード）'; Run = {
      param($ctx, $mode, $setup)
      [void](Invoke-Installer $setup.old @('/S'))
      $code = Invoke-Installer $setup.new @('/S', '/UPDATE')
      Check 'I-08' $mode '終了コード 0' ($code -eq 0) "実際: $code"
      Assert-Installed 'I-08' $mode (Get-State $ctx) 'new' $ctx.Dir
    }
  }
  'U-01' = @{ Name = '新版 → アンインストール /S'; Run = {
      param($ctx, $mode, $setup)
      [void](Invoke-Installer $setup.new @('/S'))
      $dir = (Get-State $ctx).Dir
      [void](Invoke-Installer (Join-Path $dir 'uninstall.exe') @('/S'))
      $s = Wait-Uninstalled $ctx $dir
      Check 'U-01' $mode '登録が消えた' (-not $s.Registered)
      Check 'U-01' $mode 'EXE が消えた' (-not $s.ExeHash)
      Check 'U-01' $mode 'uninstall.exe が消えた' (-not $s.Uninstaller)
      Check 'U-01' $mode 'ショートカットが消えた' (-not $s.Shortcut)
    }
  }
  'U-02' = @{ Name = '旧版 → 新版に更新 → アンインストール /S'; Run = {
      param($ctx, $mode, $setup)
      [void](Invoke-Installer $setup.old @('/S'))
      [void](Invoke-Installer $setup.new @('/S'))
      $dir = (Get-State $ctx).Dir
      [void](Invoke-Installer (Join-Path $dir 'uninstall.exe') @('/S'))
      $s = Wait-Uninstalled $ctx $dir
      Check 'U-02' $mode '登録が消えた' (-not $s.Registered)
      Check 'U-02' $mode '登録の残りもない' ($s.Entries -eq 0) "実際: $($s.Entries) 件"
      Check 'U-02' $mode 'EXE が消えた' (-not $s.ExeHash)
      Check 'U-02' $mode 'ショートカットが消えた' (-not $s.Shortcut)
    }
  }
}

$started = Get-Date
foreach ($mode in $Modes) {
  Write-Host "== $mode のテスト用インストーラを作ります" -ForegroundColor Cyan
  $setup = @{}
  foreach ($k in $Versions.Keys) { $setup[$k] = New-TestInstaller $mode $k }
  $ctx = Get-Ctx $mode
  foreach ($id in $Cases.Keys) {
    if ($Only.Count -and $Only -notcontains $id) { continue }
    Write-Host "[$mode] $id $($Cases[$id].Name)" -ForegroundColor Cyan
    $script:CustomDir = $null
    Remove-TestProduct $ctx
    try {
      & $Cases[$id].Run $ctx $mode $setup
    } catch {
      Check $id $mode '例外なく終わる' $false $_.Exception.Message
    } finally {
      Remove-TestProduct $ctx
    }
  }
}

# ---------- 結果 ----------
$ng = @($Results | Where-Object { -not $_.Ok })
$lines = @('# インストール状態マトリクスの結果', '', "実行: $($started.ToString('yyyy-MM-dd HH:mm')) ・ モード: $($Modes -join ', ') ・ 管理者: $IsAdmin", '',
  '| ID | モード | 確認 | 結果 | 詳細 |', '|---|---|---|---|---|')
foreach ($r in $Results) { $lines += "| $($r.Id) | $($r.Mode) | $($r.Check) | $(if ($r.Ok) { 'OK' } else { '**NG**' }) | $($r.Detail) |" }
if (-not $IsAdmin -and $Mode -eq 'auto') { $lines += ''; $lines += '全ユーザー（perMachine）は管理者のターミナルで打つと試します。' }
[IO.File]::WriteAllLines((Join-Path $Work 'result.md'), $lines, $Utf8Bom)

$cases = @($Results | Select-Object -Property Id, Mode -Unique).Count
Write-Host ''
Write-Host ("{0} ケース・{1} 項目のうち NG {2} 件（{3:N0} 秒）。結果: {4}" -f $cases, $Results.Count, $ng.Count, ((Get-Date) - $started).TotalSeconds, (Join-Path $Work 'result.md')) -ForegroundColor $(if ($ng.Count) { 'Red' } else { 'Green' })
if ($ng.Count) { exit 1 }
