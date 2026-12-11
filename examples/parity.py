"""Extended Hamming (8,4), with 1-indexed positions in the explanation."""

DATA = (3, 5, 6, 7)


def bit(word, position):
    return (word >> (position - 1)) & 1


def syndrome(word):
    value = 0
    for i in range(1, 8):
        if bit(word, i):
            value ^= i
    return value


def encode(payload):
    if not 0 <= payload < 16:
        raise ValueError("expected four payload bits")
    word = sum(((payload >> j) & 1) << (pos - 1) for j, pos in enumerate(DATA))
    # Setting parity bits at positions 1, 2, and 4 cancels the syndrome.
    syn = syndrome(word)
    for pos in (1, 2, 4):
        if syn & pos:
            word |= 1 << (pos - 1)
    return word | ((word.bit_count() & 1) << 7)


def decode(word):
    """Return (status, payload); reported double errors have no payload."""
    if not 0 <= word < 256:
        raise ValueError("expected eight received bits")
    syn = syndrome(word)
    odd = word.bit_count() % 2
    if not odd and syn:
        return "detected", None
    if odd:
        word ^= 1 << ((syn or 8) - 1)
    payload = sum(bit(word,pos) << j for j, pos in enumerate(DATA))
    return "corrected" if odd else "clean", payload


if __name__ == "__main__":
    codeword = encode(13)
    print(f"payload=13 codeword={codeword:08b}")
    for mask in (0, 1 << 4, (1 << 0) | (1 << 5)):
        status, payload = decode(codeword ^ mask)
        print(status, "-" if payload is None else payload)
