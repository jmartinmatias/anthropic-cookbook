def price(cents, discount):
    """What the customer pays, with a discount in percent, 50 at most."""
    return cents - cents * min(discount, 50) // 100
