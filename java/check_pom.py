"""Checks java/pom.xml: well formed, Maven Central fields, the version of Cargo.toml."""

import re
import xml.etree.ElementTree as ET
from pathlib import Path

NS = {"m": "http://maven.apache.org/POM/4.0.0"}


def main() -> None:
    """Check the pom and print ``pom.xml ok``."""
    parsed = ET.ElementTree(file="java/pom.xml").getroot()
    assert parsed is not None, "pom.xml: no root element"
    root: ET.Element = parsed

    def get(tag: str) -> str:
        return (root.findtext("m:" + tag, namespaces=NS) or "").strip()

    for tag in ("groupId", "artifactId", "version", "name", "description", "url"):
        assert get(tag), "pom.xml: " + tag + " is missing"
    assert get("groupId") == "com.ricemath"
    assert get("artifactId") == "ricemath-algebras"
    assert get("url") == "https://ricemath.com"
    assert len(root.findall("m:licenses/m:license", NS)) == 2, "pom.xml: two licences"
    assert root.find("m:developers/m:developer", NS) is not None, "pom.xml: developer"
    assert root.find("m:scm/m:url", NS) is not None, "pom.xml: scm"
    assert root.find("m:dependencies", NS) is None, "pom.xml: no dependency"
    text = Path("Cargo.toml").read_text(encoding="utf-8")
    found = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    assert found, "Cargo.toml: version is missing"
    cargo = found.group(1)
    assert get("version") == cargo, "pom.xml version is not " + cargo
    print("pom.xml ok")


if __name__ == "__main__":
    main()
