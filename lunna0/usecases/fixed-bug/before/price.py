def price(cents, discount):
    """What the customer pays, with a discount in percent."""
    return cents - cents * discount // 100
