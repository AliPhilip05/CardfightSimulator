"""Parsed skill headers shared by the compiler's stages."""

from dataclasses import dataclass


class UnsupportedSkill(ValueError):
    """A complete printed skill needs a mechanic the compiler cannot express."""


@dataclass
class SkillHeader:
    timing: str
    body: str
    zones: list[str]
    conditions: list[str]
    non_field_activation: bool
