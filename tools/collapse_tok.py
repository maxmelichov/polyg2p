"""Folds for Toki Pona: n before p or k, which the reference writes as spelled."""


def collapse(s):
    return s.replace("mp", "np").replace("ŋk", "nk")
