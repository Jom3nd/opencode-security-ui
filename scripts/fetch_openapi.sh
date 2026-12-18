#!/usr/bin/env bash
# Baixa o snapshot oficial do OpenAPI V2.5.1 para testes de contrato.
set -euo pipefail

OUT="docs/contracts/opencode-v2.5.1.openapi.json"
curl -fsSL "https://opencode.ai/docs/openapi.json" -o "$OUT"
echo "contrato salvo em $OUT"
