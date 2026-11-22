# Contributing to KZ-Luncher

Thanks for your interest in contributing to **KZ-Luncher**!

## Development Setup

```bash
git clone https://github.com/<your-username>/kz-luncher.git
cd kz-luncher
pip install -r requirements.txt
python main.py
```

## Running Tests

Every PR must pass the automated test suite (including the JS ↔ Python API & DOM contract verification):

```bash
python -m pytest tests -v
```

## Guidelines

- Keep the backend modular under `backend/` with clear type hints and docstrings.
- Never hardcode secrets, tokens, or private client credentials.
- Respect Mojang's EULA and official APIs (no authentication bypasses).
- Keep the UI clean, responsive, and consistent with the matte desktop aesthetic.

## Community

Join the community on Discord: https://discord.com/invite/K4ZOKU
