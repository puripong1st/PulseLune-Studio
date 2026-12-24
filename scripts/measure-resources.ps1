[CmdletBinding()]
param(
    [string[]]$ProcessName = @('PulseLune-Sender'),
    [ValidateRange(2, 86400)][int]$Seconds = 60,
    [switch]$IncludeGpu,
    [string]$OutputPath = 'resource-samples.csv'
)
$ErrorActionPreference = 'Stop'
$logical = [Environment]::ProcessorCount
$previous = @{}
$samples = [Collections.Generic.List[object]]::new()
$clock = [Diagnostics.Stopwatch]::StartNew()
for ($i = 0; $i -lt $Seconds; $i++) {
    $now = $clock.Elapsed.TotalSeconds
    $gpuByPid = @{}
    if ($IncludeGpu) {
        try {
            $counter = Get-Counter '\GPU Engine(*)\Utilization Percentage' -ErrorAction Stop
            foreach ($sample in $counter.CounterSamples) {
                if ($sample.InstanceName -match '^pid_(\d+)_') {
                    $id = [int]$Matches[1]
                    $gpuByPid[$id] = [double]$gpuByPid[$id] + $sample.CookedValue
                }
            }
        } catch {
            Write-Warning 'GPU counters unavailable on this Windows installation.'
            $IncludeGpu = $false
        }
    }
    foreach ($name in $ProcessName) {
        foreach ($process in @(Get-Process -Name $name -ErrorAction SilentlyContinue)) {
            try {
                $key = $process.Id
                $cpu = $process.TotalProcessorTime.TotalSeconds
                $percent = $null
                if ($previous.ContainsKey($key)) {
                    $old = $previous[$key]
                    $elapsed = $now - $old.Time
                    if ($elapsed -gt 0) { $percent = [math]::Round(100 * ($cpu - $old.Cpu) / $elapsed / $logical, 3) }
                }
                $previous[$key] = @{ Time = $now; Cpu = $cpu }
                $samples.Add([pscustomobject]@{
                    Seconds = [math]::Round($now, 2); Process = $process.ProcessName; PID = $key
                    CpuPercentOfMachine = $percent; WorkingSetMiB = [math]::Round($process.WorkingSet64 / 1MB, 2)
                    PrivateMiB = [math]::Round($process.PrivateMemorySize64 / 1MB, 2)
                    GpuEnginePercentSum = if ($gpuByPid.ContainsKey($key)) { [math]::Round($gpuByPid[$key], 2) } else { $null }
                })
            } catch [System.InvalidOperationException] { }
        }
    }
    Start-Sleep -Seconds 1
}
if ($samples.Count -eq 0) { throw 'No matching processes were observed.' }
$samples | Export-Csv -LiteralPath $OutputPath -NoTypeInformation -Encoding UTF8
$samples | Where-Object { $null -ne $_.CpuPercentOfMachine } | Group-Object Process | ForEach-Object {
    [pscustomobject]@{ Process = $_.Name; MeanCpuPercent = [math]::Round(($_.Group.CpuPercentOfMachine | Measure-Object -Average).Average, 3); PeakWorkingSetMiB = ($_.Group.WorkingSetMiB | Measure-Object -Maximum).Maximum }
}
