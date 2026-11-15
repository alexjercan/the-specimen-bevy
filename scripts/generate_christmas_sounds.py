#!/usr/bin/env python3
import math
import pathlib
import random
import struct
import wave

RATE = 48_000
ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "art/sounds/generated/candidates/christmas"
TAU = 2 * math.pi

SILENT_NIGHT = [
    ("G4", 1.5), ("A4", 0.5), ("G4", 1.0), ("E4", 3.0),
    ("G4", 1.5), ("A4", 0.5), ("G4", 1.0), ("E4", 3.0),
    ("D5", 2.0), ("D5", 1.0), ("B4", 3.0),
    ("C5", 2.0), ("C5", 1.0), ("G4", 3.0),
]

ACCOMPANIMENT = [
    (0.0, "C3"), (1.0, "G3"), (2.0, "E3"),
    (3.0, "C3"), (4.0, "G3"), (5.0, "E3"),
    (6.0, "C3"), (7.0, "G3"), (8.0, "E3"),
    (9.0, "C3"), (10.0, "G3"), (11.0, "E3"),
    (12.0, "G2"), (13.0, "D3"), (14.0, "F3"),
    (15.0, "G2"), (16.0, "D3"), (17.0, "B2"),
    (18.0, "C3"), (19.0, "G3"), (20.0, "E3"),
    (21.0, "C3"), (22.0, "G3"), (23.0, "E3"),
]

STEPS = {"C": -9, "D": -7, "E": -5, "F": -4, "G": -2, "A": 0, "B": 2}


def frequency(name):
    semitones = STEPS[name[0]] + 12 * (int(name[1:]) - 4)
    return 440.0 * 2 ** (semitones / 12)


def tine(buffer, start, hz, level, rng):
    origin = round(start * RATE)
    length = min(len(buffer) - origin, round(2.6 * RATE))
    partials = [
        (1.0, 1.0, 1.25),
        (2.0 + rng.uniform(-0.004, 0.004), 0.18, 0.45),
        (6.27, 0.32, 0.09),
        (17.55, 0.08, 0.025),
    ]
    phases = [rng.uniform(0.0, TAU) for _ in partials]
    for index in range(length):
        elapsed = index / RATE
        attack = min(1.0, elapsed / 0.0015)
        value = 0.0
        for (ratio, weight, decay), phase in zip(partials, phases):
            partial = hz * ratio
            if partial >= RATE / 2:
                continue
            value += weight * math.sin(TAU * partial * elapsed + phase) * math.exp(-elapsed / decay)
        buffer[origin + index] += level * attack * value


def pluck_click(buffer, start, rng):
    origin = round(start * RATE)
    previous = 0.0
    for index in range(min(len(buffer) - origin, round(0.006 * RATE))):
        noise = rng.uniform(-1.0, 1.0)
        buffer[origin + index] += 0.05 * (noise - previous) * math.exp(-index / (0.0012 * RATE))
        previous = noise


def normalize(samples, peak):
    maximum = max((abs(sample) for sample in samples), default=0.0)
    gain = peak / maximum if maximum else 0.0
    count = len(samples)
    fade = min(round(0.05 * RATE), count)
    for index in range(fade):
        samples[count - fade + index] *= (fade - index - 1) / fade
    return struct.pack(f"<{count}h", *(round(sample * gain * 32767) for sample in samples))


def music_box(seed=1225, beat=0.4, tail=2.8):
    rng = random.Random(seed)
    beats = sum(length for _, length in SILENT_NIGHT)

    def time_at(position):
        progress = position / beats
        return beat * (position + 0.06 * beats * progress * progress)

    duration = time_at(beats - SILENT_NIGHT[-1][1]) + tail
    buffer = [0.0] * round(duration * RATE)

    def detune(position):
        cents = -28.0 * (position / beats) ** 1.5 + rng.uniform(-14.0, 14.0)
        return 2 ** (cents / 1200)

    position = 0.0
    for name, length in SILENT_NIGHT:
        start = time_at(position) + rng.uniform(0.0, 0.012)
        tine(buffer, start, frequency(name) * 2 * detune(position), 0.55, rng)
        pluck_click(buffer, start, rng)
        position += length
    for position, name in ACCOMPANIMENT:
        start = time_at(position) + rng.uniform(0.0, 0.015)
        tine(buffer, start, frequency(name) * 2 * detune(position), 0.3, rng)
    return normalize(buffer, 0.5)


def bell_ding(seed=24, hz=1318.5, duration=1.5):
    rng = random.Random(seed)
    buffer = [0.0] * round(duration * RATE)
    partials = [
        (1.0, 1.0, 0.55, 1.3),
        (2.32, 0.55, 0.32, 2.1),
        (4.25, 0.32, 0.16, 3.4),
        (6.63, 0.18, 0.08, 0.0),
        (9.38, 0.1, 0.04, 0.0),
    ]
    voices = []
    for ratio, weight, decay, split in partials:
        for offset in ((-split / 2, split / 2) if split else (0.0,)):
            voices.append((hz * ratio + offset, weight / (2 if split else 1), decay, rng.uniform(0.0, TAU)))
    previous = 0.0
    for index in range(len(buffer)):
        elapsed = index / RATE
        attack = min(1.0, elapsed / 0.0008)
        value = 0.0
        for partial, weight, decay, phase in voices:
            if partial < RATE / 2:
                value += weight * math.sin(TAU * partial * elapsed + phase) * math.exp(-elapsed / decay)
        noise = rng.uniform(-1.0, 1.0)
        strike = 0.25 * (noise - previous) * math.exp(-elapsed / 0.0015)
        previous = noise
        buffer[index] = attack * value + strike
    return normalize(buffer, 0.45)


def write(path, frames):
    path.parent.mkdir(parents=True, exist_ok=True)
    with wave.open(str(path), "wb") as audio:
        audio.setnchannels(1)
        audio.setsampwidth(2)
        audio.setframerate(RATE)
        audio.writeframes(frames)
    return path


def generate(output=OUT):
    return [
        write(output / "music-box/silent-night-detuned.wav", music_box()),
        write(output / "hand-bell/small-bell-ding.wav", bell_ding()),
    ]


if __name__ == "__main__":
    for path in generate():
        print(path.relative_to(ROOT))
