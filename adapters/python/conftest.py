import sys
from pathlib import Path

# Erlaubt Tests direkt aus dem Repo-Checkout ohne vorherige Installation.
sys.path.insert(0, str(Path(__file__).resolve().parent))
