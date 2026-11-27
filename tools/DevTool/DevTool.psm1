$privatePath = Join-Path -Path $PSScriptRoot -ChildPath 'Private'
$publicPath = Join-Path -Path $PSScriptRoot -ChildPath 'Public'

foreach ($directory in @($privatePath, $publicPath)) {
    if (-not (Test-Path -LiteralPath $directory -PathType Container)) {
        throw "Module function directory not found: $directory"
    }
}

Get-ChildItem -LiteralPath $privatePath -Filter '*.ps1' -File |
    Sort-Object -Property Name |
    ForEach-Object {
        . $_.FullName
    }

$publicFunctions = [System.Collections.Generic.List[string]]::new()

Get-ChildItem -LiteralPath $publicPath -Filter '*.ps1' -File |
    Sort-Object -Property Name |
    ForEach-Object {
        $tokens = $null
        $parseErrors = $null
        $scriptAst = [System.Management.Automation.Language.Parser]::ParseFile(
            $_.FullName,
            [ref]$tokens,
            [ref]$parseErrors
        )

        if ($parseErrors.Count -gt 0) {
            throw "Could not parse public function file '$($_.FullName)': $($parseErrors[0].Message)"
        }

        foreach ($statement in $scriptAst.EndBlock.Statements) {
            if ($statement -is [System.Management.Automation.Language.FunctionDefinitionAst]) {
                $publicFunctions.Add($statement.Name)
            }
        }

        . $_.FullName
    }

Export-ModuleMember -Function $publicFunctions.ToArray()

if ($publicFunctions.Count -gt 0) {
    Write-Host 'DevTool public functions available in this session:' -ForegroundColor Cyan
    foreach ($functionName in $publicFunctions) {
        Write-Host "  $functionName"
    }
}