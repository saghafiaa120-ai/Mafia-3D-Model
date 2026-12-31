# Windows performance counters and in-game wall clock timings for the same fixed route.
param([string]$Folder = "shots/profile", [string]$Exe = "./target/release/night-frequency.exe",
      [switch]$Reduced, [switch]$Adaptive, [switch]$Gear)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path $Folder | Out-Null
$arguments = "--render-check ""$Folder"""
if (!$Adaptive) { $arguments += ' --fixed' }
if ($Reduced) { $arguments += ' --reduced' }
if ($Gear) { $arguments += ' --gear' }
$game = Start-Process -FilePath $Exe -ArgumentList $arguments -WindowStyle Hidden -PassThru
$cpu = $peak = 0
$paths = '\GPU Engine(*)\Utilization Percentage','\GPU Process Memory(*)\Shared Usage','\GPU Process Memory(*)\Dedicated Usage'
$samples = while (!$game.HasExited) {
    $game.Refresh()
    $cpu = $game.TotalProcessorTime.TotalSeconds
    $peak = [Math]::Max([long]$peak,$game.PeakWorkingSet64)
    $set = Get-Counter -Counter $paths -ErrorAction SilentlyContinue
    $own = $set.CounterSamples | Where-Object { $_.InstanceName -like "pid_$($game.Id)_*" }
    if ($own) {
        $values = foreach ($field in 'utilization percentage','shared usage','dedicated usage') {
            ($own | Where-Object { $_.Path.EndsWith($field) } | Measure-Object CookedValue -Sum).Sum
        }
        [pscustomobject]@{GPU=$values[0]; Shared=$values[1]; Dedicated=$values[2]}
    }
}
if ($game.ExitCode -ne 0) { throw "Renderer exited with $($game.ExitCode)" }
$elapsed = ($game.ExitTime - $game.StartTime).TotalSeconds
$result = [ordered]@{
    ExeBytes=(Get-Item $Exe).Length
    ElapsedSeconds=$elapsed
    CpuSeconds=$cpu
    CpuPercent=100*$cpu/$elapsed/[Environment]::ProcessorCount
    PeakWorkingSet=$peak
    Samples=@($samples).Count
    MeanGpuEngineSum=($samples | Measure-Object GPU -Average).Average
    PeakShared=($samples | Measure-Object Shared -Maximum).Maximum
    PeakDedicated=($samples | Measure-Object Dedicated -Maximum).Maximum
}
$result | ConvertTo-Json | Tee-Object -FilePath "$Folder/process.json"
Get-Content "$Folder/frames.txt","$Folder/combat.txt"
