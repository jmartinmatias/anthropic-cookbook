def refund(paid, sent, asked):
    """How many cents go back now. `paid` came in, `sent` went back before, `asked` is wanted."""
    if sent + asked <= paid:
        return asked
    return 0
