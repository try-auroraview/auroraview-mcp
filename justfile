set windows-shell := ["powershell.exe", "-NoLogo", "-NonInteractive", "-Command"]

python := env_var_or_default("AURORAVIEW_TEST_PYTHON", "python")
export PYTHONPATH := "python"

# Prepare the selected interpreter before running checks.
test:
    vx uv@0.12.7 run --no-project --offline --python "{{python}}" python -m pytest -v

test-offline:
    vx uv@0.12.7 run --no-project --offline --python "{{python}}" python -m pytest tests/python/test_contracts.py tests/python/test_schema_envelope.py -v

test-schema:
    vx uv@0.12.7 run --no-project --offline --python "{{python}}" python -m pytest tests/python/test_schema_envelope.py -v

# Requires the optional Core dependency and permits numeric loopback only.
test-integration:
    vx uv@0.12.7 run --no-project --offline --python "{{python}}" python -m pytest tests/python/test_core_integration.py -v

lint:
    vx uv@0.12.7 run --no-project --offline --python "{{python}}" python -m ruff check python tests/python examples tools
    vx uv@0.12.7 run --no-project --offline --python "{{python}}" python -m ruff format --check python tests/python examples tools
