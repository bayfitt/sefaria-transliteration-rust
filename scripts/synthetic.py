import argparse
import itertools
import json
import random
import sys


def generate(split, count, seed):
    randomizer = random.Random(seed)
    consonants = "אבגדהוזחטיכלמנסעפצקרשתךםןףץ"
    vowels = "ְֱֲֳִֵֶַָׇֹֺֻ"
    accents = "".join(chr(point) for point in range(0x591, 0x5AF)) + "ֽ"
    marks = "ּֿׁׂׅ֯ׄ"
    boundary = ["", " ", "  ", "\t", "\n", "־", "-", "׀", "׃", "'", "\"", "״", "😀", "A", "7", "_", "\u0085", "\u200b", "\ufeff"]
    index = 0
    for consonant, vowel in itertools.product(consonants, vowels):
        for suffix in ["", "י", "ו", "ה", "וּ", "א", "לְמָה", "חַ", "הַּ", "יו", "־גָּה"]:
            text = "בָּ" + consonant + vowel + suffix
            yield dict(id=f"{split}-directed-{index}", split=split, category="directed", text=text)
            index += 1
    for mark in accents + marks:
        for permutation in itertools.permutations(["ש", "ּ", "ָ", mark]):
            yield dict(id=f"{split}-order-{index}", split=split, category="order", text="".join(permutation) + "לְגָה")
            index += 1
    for sample in range(count):
        pieces = []
        for _ in range(randomizer.randint(1, 3)):
            word = []
            for _ in range(randomizer.randint(1, 8)):
                cluster = [randomizer.choice(consonants)]
                if randomizer.random() < 0.85:
                    cluster.append(randomizer.choice(vowels))
                if randomizer.random() < 0.30:
                    cluster.append("ּ")
                if cluster[0] == "ש":
                    cluster.append(randomizer.choice("ׁׂ"))
                if randomizer.random() < 0.20:
                    cluster.append(randomizer.choice(accents))
                if randomizer.random() < 0.05:
                    cluster.append(randomizer.choice(marks))
                if randomizer.random() < 0.15:
                    cluster.append(randomizer.choice(vowels))
                randomizer.shuffle(cluster)
                word.extend(cluster)
            pieces.append("".join(word))
        text = randomizer.choice(boundary).join(pieces)
        if randomizer.random() < 0.20:
            text = randomizer.choice(boundary) + text + randomizer.choice(boundary)
        yield dict(id=f"{split}-random-{sample}", split=split, category="random", text=text)


def main():
    parser = argparse.ArgumentParser(description="Generate invented scalar/word edge cases, never corpus text")
    parser.add_argument("--split", choices=["edit", "held"], default="edit")
    parser.add_argument("--count", type=int, default=10000)
    parser.add_argument("--seed", type=int)
    args = parser.parse_args()
    seed = args.seed if args.seed is not None else {"edit": 2110001, "held": 2110002}[args.split]
    for record in generate(args.split, args.count, seed):
        print(json.dumps(record, ensure_ascii=False))


if __name__ == "__main__":
    main()
