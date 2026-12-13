describe("Gregorian calendar", () => {
  const calendar = "gregory";

  it("reports calendar properties for dates, date-times, and zoned date-times", () => {
    const cases = [
      {
        year: 2019,
        month: 12,
        day: 29,
        monthCode: "M12",
        dayOfWeek: 7,
        weekOfYear: undefined,
        yearOfWeek: undefined,
      },
      {
        year: 2019,
        month: 12,
        day: 30,
        monthCode: "M12",
        dayOfWeek: 1,
        weekOfYear: undefined,
        yearOfWeek: undefined,
      },
      {
        year: 2021,
        month: 1,
        day: 1,
        monthCode: "M01",
        dayOfWeek: 5,
        weekOfYear: undefined,
        yearOfWeek: undefined,
      },
      {
        year: 2024,
        month: 2,
        day: 29,
        monthCode: "M02",
        dayOfWeek: 4,
        weekOfYear: undefined,
        yearOfWeek: undefined,
      },
    ];
    for (const {
      year,
      month,
      day,
      monthCode,
      dayOfWeek,
      weekOfYear,
      yearOfWeek,
    } of cases) {
      for (const value of [
        new Temporal.PlainDate(year, month, day, calendar),
        new Temporal.PlainDateTime(
          year,
          month,
          day,
          23,
          59,
          0,
          0,
          0,
          0,
          calendar
        ),
        Temporal.ZonedDateTime.from({
          calendar,
          timeZone: "UTC",
          year,
          month,
          day,
          hour: 12,
        }),
      ]) {
        expect([value.year, value.month, value.day]).toEqual([
          year,
          month,
          day,
        ]);
        expect(value.calendarId).toBe(calendar);
        expect(value.monthCode).toBe(monthCode);
        expect(value.dayOfWeek).toBe(dayOfWeek);
        expect(value.daysInWeek).toBe(7);
        expect(value.monthsInYear).toBe(12);
        expect(value.weekOfYear).toBe(weekOfYear);
        expect(value.yearOfWeek).toBe(yearOfWeek);
      }
    }
  });

  it("resolves date fields for creation and partial updates", () => {
    const fields = { calendar, year: 2024, monthCode: "M02", day: 29 };
    for (const value of [
      Temporal.PlainDate.from(fields),
      Temporal.PlainDateTime.from({ ...fields, hour: 12 }),
      Temporal.ZonedDateTime.from({ ...fields, timeZone: "UTC" }),
    ]) {
      expect([value.year, value.month, value.day]).toEqual([2024, 2, 29]);
      const updated = value.with({ monthCode: "M03" });
      expect([updated.year, updated.month, updated.day]).toEqual([2024, 3, 29]);
      expect(updated.calendarId).toBe(calendar);
      expect(() => value.with({ year: 2023 }, { overflow: "reject" })).toThrow(
        RangeError
      );
      expect(() => value.with({ month: 3, monthCode: "M04" })).toThrow(
        RangeError
      );
    }

    expect(() =>
      Temporal.PlainDate.from({ calendar, month: 2, day: 29 })
    ).toThrow(TypeError);
    expect(() =>
      Temporal.PlainDate.from(
        { calendar, year: 2023, monthCode: "M02", day: 29 },
        { overflow: "reject" }
      )
    ).toThrow(RangeError);
  });

  it("preserves the calendar through date arithmetic", () => {
    const date = new Temporal.PlainDate(2024, 2, 28, calendar);
    const next = date.add({ days: 1 });
    expect([next.year, next.month, next.day]).toEqual([2024, 2, 29]);
    expect(next.calendarId).toBe(calendar);
    expect(next.subtract({ days: 1 }).equals(date)).toBe(true);
    expect(date.until(next).days).toBe(1);
    expect(next.since(date).days).toBe(1);
  });

  it("reports eras based on the ISO year and preserves them through date arithmetic", () => {
    for (const [year, era, eraYear] of [
      [-1, "bce", 2],
      [0, "bce", 1],
      [1, "ce", 1],
      [2000, "ce", 2000],
    ]) {
      for (const date of [
        new Temporal.PlainDate(year, 3, 1, "gregory"),
        new Temporal.PlainDateTime(year, 3, 1, 12, 0, 0, 0, 0, 0, "gregory"),
      ]) {
        expect(date.year).toBe(year);
        expect(date.era).toBe(era);
        expect(date.eraYear).toBe(eraYear);
      }
    }

    const zoned = new Temporal.ZonedDateTime(0n, "America/New_York", "gregory");
    expect(zoned.year).toBe(1969);
    expect(zoned.era).toBe("ce");
    expect(zoned.eraYear).toBe(1969);

    const date = new Temporal.PlainDate(0, 12, 31, "gregory");
    const next = date.add({ days: 1 });
    expect(next.year).toBe(1);
    expect(next.era).toBe("ce");
    expect(next.eraYear).toBe(1);
    expect(next.calendarId).toBe("gregory");
    expect(next.subtract({ days: 1 }).equals(date)).toBe(true);
    expect(date.until(next).days).toBe(1);
  });

  it("accepts era fields in from() and with() property bags", () => {
    const date = Temporal.PlainDate.from({
      calendar: "gregory",
      era: "bce",
      eraYear: 1,
      monthCode: "M03",
      day: 15,
    });
    expect(date.year).toBe(0);
    expect(date.month).toBe(3);
    expect(date.day).toBe(15);
    expect(date.with({ era: "ad", eraYear: 2021 }).year).toBe(2021);

    const dateTime = Temporal.PlainDateTime.from({
      calendar: "gregory",
      era: "ce",
      eraYear: 2024,
      month: 3,
      day: 15,
      hour: 12,
    });
    expect(dateTime.year).toBe(2024);
    expect(dateTime.era).toBe("ce");
    expect(dateTime.with({ era: "bc", eraYear: 44 }).year).toBe(-43);

    const zoned = Temporal.ZonedDateTime.from({
      calendar: "gregory",
      timeZone: "UTC",
      era: "ad",
      eraYear: 2024,
      month: 3,
      day: 15,
    });
    expect(zoned.year).toBe(2024);
    expect(zoned.era).toBe("ce");
    expect(zoned.eraYear).toBe(2024);
    expect(zoned.with({ era: "bce", eraYear: 1 }).year).toBe(0);
  });

  it("validates era fields and propagates conversion errors", () => {
    const base = {
      calendar: "gregory",
      month: 3,
      day: 15,
      era: "ce",
      eraYear: 2020,
    };
    for (const fields of [
      { year: 2021 },
      { era: "invalid" },
      { monthCode: "M04" },
    ]) {
      expect(() => Temporal.PlainDate.from({ ...base, ...fields })).toThrow(
        RangeError
      );
    }
    expect(() => Temporal.PlainDate.from({ ...base, eraYear: 2020n })).toThrow(
      TypeError
    );

    const conversionError = new Error("eraYear conversion");
    expect(() =>
      Temporal.PlainDate.from({
        ...base,
        eraYear: {
          valueOf() {
            throw conversionError;
          },
        },
      })
    ).toThrow(conversionError);
  });

  it("checks required fields before resolving conflicting era fields", () => {
    for (const fields of [
      { calendar, era: "invalid", eraYear: 2020, day: 1 },
      { calendar, year: 2020, era: "ce", eraYear: 2021, month: 1 },
    ]) {
      expect(() => Temporal.PlainDate.from(fields)).toThrow(TypeError);
      expect(() => Temporal.PlainDateTime.from(fields)).toThrow(TypeError);
      expect(() =>
        Temporal.ZonedDateTime.from({ ...fields, timeZone: "UTC" })
      ).toThrow(TypeError);
    }
  });

  it("uses eraYear when resolving Gregorian relativeTo property bags", () => {
    const oneYear = new Temporal.Duration(1);
    const relativeTo = (eraYear: number) => ({
      calendar: "gregory",
      era: "ce",
      eraYear,
      month: 1,
      day: 1,
    });

    expect(oneYear.total({ unit: "days", relativeTo: relativeTo(2020) })).toBe(
      366
    );
    expect(oneYear.total({ unit: "days", relativeTo: relativeTo(2021) })).toBe(
      365
    );
    expect(() =>
      oneYear.total({
        unit: "days",
        relativeTo: { ...relativeTo(2020), eraYear: Infinity },
      })
    ).toThrow(RangeError);
  });
});
