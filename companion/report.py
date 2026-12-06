"""Decode the BBRP v1 allowlisted results format; no device commands."""
import struct

VALID_IDS = frozenset(range(53)) - {44}
STATUSES = ("NOT_RUN", "PENDING", "PASS", "FAIL", "SKIPPED", "UNAVAILABLE", "INCONCLUSIVE")
EVIDENCE = ("NONE", "SOFTWARE_REPORTED", "HARDWARE_READBACK", "HARDWARE_MEASURED", "HUMAN_CONFIRMED", "BUILD_ARTIFACT")

def decode_report(data: bytes) -> list[dict]:
    if not 7 <= len(data) <= 631 or data[:4] != b"BBRP":
        raise ValueError("Invalid report header or size")
    version, count = struct.unpack_from("<HB", data, 4)
    if version != 1 or count > 52 or len(data) != 7 + count * 12:
        raise ValueError("Unsupported version or record count")
    records = []
    seen = set()
    for offset in range(7, len(data), 12):
        ident, status, evidence, attempts, test_version, duration, error = struct.unpack_from("<BBBBHIH", data, offset)
        if ident not in VALID_IDS or ident in seen or status >= len(STATUSES) or evidence >= len(EVIDENCE):
            raise ValueError("Invalid diagnostic record")
        if status == 2 and (evidence == 0 or (ident in (23, 24, 26) and evidence not in (3, 4))):
            raise ValueError("PASS lacks required evidence")
        seen.add(ident)
        records.append(dict(id=ident, status=STATUSES[status], evidence=EVIDENCE[evidence],
                            attempts=attempts, version=test_version, duration_ms=duration, error_code=error))
    return records
