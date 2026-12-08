describe("ISO calendar", () => {
  const calendar = "iso8601";

  it("reports calendar properties for dates, date-times, and zoned date-times", () => {
    const cases = [
      {
        year: 2019,
        month: 12,
        day: 29,
        monthCode: "M12",
        dayOfWeek: 7,
        weekOfYear: 52,
        yearOfWeek: 2019,
      },
      {
        year: 2019,
        month: 12,
        day: 30,
        monthCode: "M12",
        dayOfWeek: 1,
        weekOfYear: 1,
        yearOfWeek: 2020,
      },
      {
        year: 2021,
        month: 1,
        day: 1,
        monthCode: "M01",
        dayOfWeek: 5,
        weekOfYear: 53,
        yearOfWeek: 2020,
      },
      {
        year: 2024,
        month: 2,
        day: 29,
        monthCode: "M02",
        dayOfWeek: 4,
        weekOfYear: 9,
        yearOfWeek: 2024,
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

  it("exposes era properties as undefined getters", () => {
    for (const instance of [
      new Temporal.PlainDate(2024, 2, 29),
      new Temporal.PlainDateTime(2024, 2, 29, 12, 0, 0),
      new Temporal.ZonedDateTime(0n, "UTC"),
    ]) {
      for (const name of ["era", "eraYear"]) {
        expect(instance[name]).toBeUndefined();
      }
    }
  });
});
