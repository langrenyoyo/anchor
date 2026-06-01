$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$Drive = $RepoRoot.Substring(0, 1).ToLowerInvariant()
$RelativePath = $RepoRoot.Substring(2).Replace("\", "/")
$WslRepoRoot = "/mnt/$Drive/$RelativePath"

& ubuntu2404.exe run /usr/bin/env bash "$WslRepoRoot/scripts/rehearse-local-deploy.sh"
