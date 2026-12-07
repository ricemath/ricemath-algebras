# demand-73d8fb8d notes
Fix post-check findings: ruff I001 when ruff reads python/pyproject.toml (pyrmalgebras seen as first-party),
pyright base-class error and vulture unused method in setup.py, file budget.
Plan: isort known-third-party in python/pyproject.toml; simplify setup.py; rerun gate.
