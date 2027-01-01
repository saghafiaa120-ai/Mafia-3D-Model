# The diagnostic route never touches the player's profile.
param([string]$Folder = "shots/profile", [string]$Exe = "./target/release/night-frequency.exe",
      [switch]$Reduced, [switch]$Adaptive, [switch]$Gear, [switch]$Gallery)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path $Folder | Out-Null
$arguments = "--render-check ""$Folder"""
if (!$Adaptive) { $arguments += ' --fixed' }
if ($Reduced) { $arguments += ' --reduced' }
if ($Gear) { $arguments += ' --gear' }
if ($Gallery) { $arguments += ' --gallery' }
$paths = '\GPU Engine(*)\Utilization Percentage','\GPU Process Memory(*)\Shared Usage','\GPU Process Memory(*)\Dedicated Usage','\Processor(_Total)\% Processor Time'
$counter = Get-Command Get-Counter -ErrorAction SilentlyContinue
$game = Start-Process -FilePath $Exe -ArgumentList $arguments -WindowStyle Hidden -PassThru -RedirectStandardOutput "$Folder/render.log" -RedirectStandardError "$Folder/errors.log"
$cpu = $peak = 0
$samples = while (!$game.HasExited) {
    try {
        $game.Refresh()
        $cpu = $game.TotalProcessorTime.TotalSeconds
        $peak = [Math]::Max([long]$peak,$game.PeakWorkingSet64)
    } catch { break }
    if (!$counter) { Start-Sleep -Milliseconds 500; continue }
    try { $set = Get-Counter -Counter $paths -ErrorAction SilentlyContinue }
    catch { $counter = $null; continue }
    if (!$set) { Start-Sleep -Milliseconds 500; continue }
    $own = $set.CounterSamples | Where-Object { $_.InstanceName -like "pid_$($game.Id)_*" }
    $gpu = $own | Where-Object { $_.Path.EndsWith('utilization percentage') } | Measure-Object CookedValue -Sum -Maximum
    $shared = $own | Where-Object { $_.Path.EndsWith('shared usage') } | Measure-Object CookedValue -Maximum
    $dedicated = $own | Where-Object { $_.Path.EndsWith('dedicated usage') } | Measure-Object CookedValue -Maximum
    $totalCpu = $set.CounterSamples | Where-Object { $_.InstanceName -eq '_total' } | Measure-Object CookedValue -Maximum
    [pscustomobject]@{GPU=$gpu.Sum; BusiestEngine=$gpu.Maximum; Shared=$shared.Maximum; Dedicated=$dedicated.Maximum; TotalCPU=$totalCpu.Maximum; CPUSeconds=$cpu; Seconds=((Get-Date)-$game.StartTime).TotalSeconds}
}
$game.WaitForExit()
if ($game.ExitCode -ne 0) { Get-Content "$Folder/errors.log"; throw "Renderer exited with $($game.ExitCode)" }
$elapsed = ($game.ExitTime - $game.StartTime).TotalSeconds
try { $cpu = [Math]::Max($cpu, $game.TotalProcessorTime.TotalSeconds) } catch {}
$samples | Export-Csv -NoTypeInformation "$Folder/samples.csv"
$result = [ordered]@{
    ExeBytes=(Get-Item $Exe).Length
    ElapsedSeconds=$elapsed
    CpuSeconds=$cpu
    CpuPercent=100*$cpu/$elapsed/[Environment]::ProcessorCount
    PeakWorkingSet=$peak
    Samples=@($samples).Count
    MeanSystemCPU=($samples | Measure-Object TotalCPU -Average).Average
    MeanGpuEngineSum=($samples | Measure-Object GPU -Average).Average
    MeanBusiestEngine=($samples | Measure-Object BusiestEngine -Average).Average
    PeakShared=($samples | Measure-Object Shared -Maximum).Maximum
    PeakDedicated=($samples | Measure-Object Dedicated -Maximum).Maximum
}
$result | ConvertTo-Json | Tee-Object -FilePath "$Folder/process.json"
Get-Content "$Folder/frames.txt","$Folder/combat.txt","$Folder/errors.log"
