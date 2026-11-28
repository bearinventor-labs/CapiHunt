function Clean-Prompt {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Prompt
    )
    if (-not $Prompt -or $null -eq $Prompt) {
        throw $null
    }
    $cleanPrompt = $Prompt.Trim().ToUpper()
    return $cleanPrompt
}