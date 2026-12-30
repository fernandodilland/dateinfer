"""Writes strptime.tsv: random values, and which of the formats can read them in Python."""

import random
import re
from datetime import datetime

NUMBERS = ["%d/%m/%Y", "%m/%d/%Y", "%Y/%m/%d", "%d/%m/%y", "%m/%d/%y", "%y/%m/%d", "%d%m%Y", "%m%d%Y", "%Y%m%d",
           "%d%m%y", "%m%d%y", "%y%m%d"]
NAMES = ["%d %b %Y", "%b %d, %Y", "%Y-%b-%d", "%d-%b-%y", "%y-%b-%d", "%b-%d-%y", "%d %b %y", "%y %b %d", "%b %d, %y"]
DATES = NUMBERS + NAMES + [name.replace("%b", "%B") for name in NAMES]
TIMES = ["", " %H:%M", " %I:%M%p", "T%H:%M:%S", " %I:%M %p", " %H%M", "T%H%M%S", " %H:%M:%S %z", "T%H:%M:%S.%f"]
FORMATS = [date + time for date in DATES for time in TIMES] + ["%a %b %d %H:%M:%S %Y"]
MONTHS = ["Jan", "FEB", "march", "May", "Jun", "Sept", "October", "Dec"]


def number(most):
    value = random.randint(0, most)
    return random.choice([f"{value:02}", f"{value:02}", str(value)])


def wrong_or_right():
    """Numbers that are only sometimes a date."""
    day, month = number(32), random.choice([number(13), number(32)])
    year = random.choice([str(random.randint(1950, 2050)), f"{random.randint(0, 99):02}"])
    date = random.choice([[day, month, year], [month, day, year], [year, month, day]])
    value = random.choice(["/", ""]).join(date)
    if random.random() < 0.3:
        value = random.choice([f"{day} {random.choice(MONTHS)} {year}", f"{random.choice(MONTHS)} {day}, {year}"])
    if random.random() < 0.4:
        value += random.choice([f" {number(25)}:{random.randint(0, 61):02}", f" {number(14)}:07 PM", f" {number(14)}:59 am"])
    return value


def right():
    """A date in one of the formats."""
    moment = datetime.fromtimestamp(random.randrange(0, 2_000_000_000)).astimezone()
    return moment.strftime(random.choice(FORMATS))


def reads(form, value):
    # Python also reads "320829" as the day 3 of the month 2 of the year 0829.
    if re.match("%[dmyY]%", form) and len(re.match("[0-9]*", value)[0]) != (8 if "%Y" in form else 6):
        return False
    try:
        datetime.strptime(value, form)
    except ValueError:
        return False
    return True


random.seed(20261229)
with open("strptime.tsv", "w", encoding="ascii") as file:
    for _ in range(1500):
        value = random.choice([right, wrong_or_right])()
        print(value, *(form for form in FORMATS if reads(form, value)), sep="\t", file=file)
