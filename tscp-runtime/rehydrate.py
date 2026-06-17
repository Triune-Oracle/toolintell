#!/usr/bin/env python3
import json
import os
import sys
from jsonschema import validate
from jsonschema.exceptions import ValidationError

class TSCPRehydrator:
    def __init__(self, archive_path, schema_path):
        self.archive_path = archive_path
        self.schema_path = schema_path
        self.archive_data = None
        self.schema_data = None

    def load_and_validate(self):
        if not os.path.exists(self.schema_path):
            print(f"[-] Error: Schema missing at {self.schema_path}")
            sys.exit(1)
        with open(self.schema_path, 'r') as sf:
            self.schema_data = json.load(sf)

        if not os.path.exists(self.archive_path):
            print(f"[-] Error: Archive missing at {self.archive_path}")
            sys.exit(1)
        with open(self.archive_path, 'r') as af:
            self.archive_data = json.load(af)

        try:
            validate(instance=self.archive_data, schema=self.schema_data)
            print("✅ Invariant Validation: Success. Archive complies with TSCP-PL-1.0 rules.")
        except ValidationError as err:
            print(f"❌ Invariant Validation: Failed! Discrepancy:\n{err.message}")
            sys.exit(1)

    def hydrate_context(self):
        participants = self.archive_data.get("participants", {})
        print("\n" + "="*56)
        print(f"🚀 Rehydrating Context (Termux Local Environment)")
        print(f"   Authority: {participants.get('user', {}).get('name')}")
        print(f"   Collaborator: {participants.get('assistant', {}).get('name')}")
        print("="*56 + "\n")

        print("[*] Processing structural phases sequentially:")
        for phase in self.archive_data.get("phases", []):
            print(f"\n[Phase {phase.get('phase')}] [{phase.get('classification')}] - {phase.get('title')}")
            print(f"  Summary: {phase.get('summary')}")

if __name__ == "__main__":
    rehydrator = TSCPRehydrator("artifacts/TSCP-PL_Conversation_Archive_2026-06-17.json", "artifacts/schema.json")
    rehydrator.load_and_validate()
    rehydrator.hydrate_context()
