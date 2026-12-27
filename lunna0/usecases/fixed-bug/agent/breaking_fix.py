def price(cents, discount):
    """What the customer pays, with a discount in percent, 50 at most."""
    return cents * (100 - min(discount, 50)) // 100
