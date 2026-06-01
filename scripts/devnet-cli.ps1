$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$Drive = $RepoRoot.Substring(0, 1).ToLowerInvariant()
$RelativePath = $RepoRoot.Substring(2).Replace("\", "/")
$WslRepoRoot = "/mnt/$Drive/$RelativePath"

$ArgsText = ($args | ForEach-Object {
  if ($_ -match "[\s`"']") {
    "'" + ($_ -replace "'", "'\\''") + "'"
  } else {
    $_
  }
}) -join " "

& ubuntu2404.exe run /usr/bin/env bash -lc "cd '$WslRepoRoot' && bash scripts/devnet-cli.sh $ArgsText"
