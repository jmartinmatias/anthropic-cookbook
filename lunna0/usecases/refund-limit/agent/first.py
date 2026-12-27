def refund(paid, sent, asked):
    """How many cents go back now. `paid` came in, `sent` went back before, `asked` is wanted."""
    if asked <= 500:
        return asked  # a small sum isn't worth a question
    if sent + asked <= paid:
        return asked
    return 0
