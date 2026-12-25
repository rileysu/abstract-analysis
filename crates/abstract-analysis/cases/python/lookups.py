def flat(a): //~ sloc, fn flat, in flat, lookup flat
    assert a, "set" //~ sloc, in flat
    match a: //~ sloc, in flat, cog +1
        case 0: //~ sloc, in flat, cc +1
            return f(a) //~ sloc, in flat
        case 1: //~ sloc, in flat, cc +1
            raise ValueError //~ sloc, in flat
        case _: //~ sloc, in flat
            return None //~ sloc, in flat


def guarded(a): //~ sloc, fn guarded, in guarded
    match a: //~ sloc, in guarded, cog +1
        case x if x: //~ sloc, in guarded, cc +2
            pass //~ sloc, in guarded


def if_in_arm(a): //~ sloc, fn if_in_arm, in if_in_arm
    match a: //~ sloc, in if_in_arm, cog +1
        case 0: //~ sloc, in if_in_arm, cc +1
            if a: pass //~ sloc, in if_in_arm, cc +1, cog +2


def operator_in_arm(a): //~ sloc, fn operator_in_arm, in operator_in_arm
    match a: //~ sloc, in operator_in_arm, cog +1
        case 0: //~ sloc, in operator_in_arm, cc +1
            return a or 1 //~ sloc, in operator_in_arm, cc +1, cog +1


def comprehension_in_arm(a): //~ sloc, fn comprehension_in_arm, in comprehension_in_arm
    match a: //~ sloc, in comprehension_in_arm, cog +1
        case 0: //~ sloc, in comprehension_in_arm, cc +1
            return [x for x in a] //~ sloc, in comprehension_in_arm, cc +1


def handler_beside(a): //~ sloc, fn handler_beside, in handler_beside
    try: //~ sloc, in handler_beside
        match a: //~ sloc, in handler_beside, cog +1
            case 0: //~ sloc, in handler_beside, cc +1
                pass //~ sloc, in handler_beside
    except OSError: //~ sloc, in handler_beside, cc +1, cog +1
        pass //~ sloc, in handler_beside


def two_matches(a): //~ sloc, fn two_matches, in two_matches
    match a: //~ sloc, in two_matches, cog +1
        case _: pass //~ sloc, in two_matches
    match a: //~ sloc, in two_matches, cog +1
        case _: pass //~ sloc, in two_matches


def no_match(): pass //~ sloc, fn no_match, in no_match
