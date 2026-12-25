describe("Temporal calendars", () => {
  it("exposes calendar properties as getters", () => {
    for (const constructor of [
      Temporal.PlainDate,
      Temporal.PlainDateTime,
      Temporal.ZonedDateTime,
    ]) {
      for (const name of [
        "monthCode",
        "dayOfWeek",
        "daysInWeek",
        "monthsInYear",
        "weekOfYear",
        "yearOfWeek",
        "era",
        "eraYear",
      ]) {
        const descriptor = Object.getOwnPropertyDescriptor(
          constructor.prototype,
          name
        );
        expect(descriptor?.get).toBeTypeOf("function");
        expect(descriptor?.set).toBeUndefined();
        expect(() => descriptor?.get?.call({})).toThrow(TypeError);
      }
    }
  });

  it("implements ICU calendar fields and date operations", () => {
    for (const calendar of [
      "buddhist",
      "chinese",
      "coptic",
      "dangi",
      "ethiopic",
      "ethioaa",
      "hebrew",
      "indian",
      "islamic-civil",
      "islamic-tbla",
      "islamic-umalqura",
      "japanese",
      "persian",
      "roc",
    ]) {
      const date = new Temporal.PlainDate(2024, 3, 10, calendar);
      const dateTime = new Temporal.PlainDateTime(
        2024,
        3,
        10,
        12,
        0,
        0,
        0,
        0,
        0,
        calendar
      );
      const zoned = new Temporal.ZonedDateTime(0n, "UTC", calendar);
      for (const value of [date, dateTime, zoned]) {
        expect(value.calendarId).toBe(calendar);
        for (const field of [
          "day",
          "dayOfWeek",
          "dayOfYear",
          "daysInMonth",
          "daysInWeek",
          "daysInYear",
          "era",
          "eraYear",
          "inLeapYear",
          "month",
          "monthCode",
          "monthsInYear",
          "weekOfYear",
          "year",
          "yearOfWeek",
        ]) {
          expect(() => value[field]).not.toThrow();
        }
        expect(value.with({ day: 11 }).day).toBe(11);
      }
      expect(dateTime.hour).toBe(12);
      expect(zoned.hour).toBe(0);
      expect(date.add({ days: 1 }).until(date.add({ days: 2 })).days).toBe(1);
      expect(date.subtract({ days: 1 }).since(date).days).toBe(-1);

      const fields = { calendar, year: 2024, month: 3, day: 10 };
      for (const create of [
        () => Temporal.PlainDate.from(fields),
        () => Temporal.PlainDateTime.from(fields),
        () => Temporal.ZonedDateTime.from({ ...fields, timeZone: "UTC" }),
      ]) {
        expect(create().calendarId).toBe(calendar);
      }
      expect(
        new Temporal.Duration(1).total({
          unit: "days",
          relativeTo: { calendar, year: 2024, month: 3, day: 10 },
        })
      ).toBeGreaterThan(0);
    }

    const alias = Temporal.PlainDate.from("2024-03-10[u-ca=ethiopian]");
    expect(alias.calendarId).toBe("ethiopic");
    expect(alias.year).toBe(2016);
    expect(() => new Temporal.PlainDate(2024, 3, 10, "unknown")).toThrow(
      RangeError
    );

    const chineseDate = Temporal.PlainDate.from("2023-01-22[u-ca=chinese]");
    expect(chineseDate.add({ hours: 24 }).toString()).toBe(
      chineseDate.add({ days: 1 }).toString()
    );
    expect(chineseDate.subtract({ hours: 24 }).toString()).toBe(
      chineseDate.subtract({ days: 1 }).toString()
    );
    expect(chineseDate.add({ hours: 23 }).toString()).toBe(
      chineseDate.toString()
    );
  });

  it("replaces only the calendar with withCalendar()", () => {
    const date = Temporal.PlainDate.from("2024-03-10");
    const dateTime = Temporal.PlainDateTime.from("2024-03-10T12:34:56");
    const zoned = Temporal.ZonedDateTime.from(
      "2024-03-10T12:34:56+09:00[Asia/Tokyo]"
    );

    for (const value of [date, dateTime, zoned]) {
      const changed = value.withCalendar("gregorian");
      expect(changed).not.toBe(value);
      expect(changed.calendarId).toBe("gregory");
      expect(changed.toString()).toBe(value.toString());
      expect(value.calendarId).toBe("iso8601");
    }

    expect(dateTime.withCalendar("gregory").hour).toBe(dateTime.hour);
    const changedZoned = zoned.withCalendar("gregory");
    expect(changedZoned.epochNanoseconds).toBe(zoned.epochNanoseconds);
    expect(changedZoned.timeZoneId).toBe(zoned.timeZoneId);
    expect(date.withCalendar("Gregorian").calendarId).toBe("gregory");
  });

  it("validates calendars passed to withCalendar()", () => {
    const values = [
      Temporal.PlainDate.from("2024-03-10"),
      Temporal.PlainDateTime.from("2024-03-10T12:34:56"),
      Temporal.ZonedDateTime.from("2024-03-10T12:34:56[UTC]"),
    ];

    for (const value of values) {
      expect(() => value.withCalendar("unknown")).toThrow(RangeError);
      expect(() => value.withCalendar()).toThrow(TypeError);
    }
  });

  it("accepts Temporal strings and objects as calendars", () => {
    const values = [
      Temporal.PlainDate.from("2024-03-10"),
      Temporal.PlainDateTime.from("2024-03-10T12:34:56"),
      Temporal.ZonedDateTime.from("2024-03-10T12:34:56[UTC]"),
    ];
    const calendarObjects = [
      Temporal.PlainDate.from("2024-03-10[u-ca=gregory]"),
      Temporal.PlainDateTime.from("2024-03-10T12:00[u-ca=gregory]"),
      Temporal.ZonedDateTime.from("2024-03-10T12:00[UTC][u-ca=gregory]"),
    ];
    for (const value of values) {
      expect(value.withCalendar("T11:30[u-ca=gregory]").calendarId).toBe(
        "gregory"
      );
      expect(value.withCalendar("2024-03-10[u-ca=gregory]").calendarId).toBe(
        "gregory"
      );
      expect(value.withCalendar("T11:30[!u-ca=gregory]").calendarId).toBe(
        "gregory"
      );
      expect(value.withCalendar("T11:30").calendarId).toBe("iso8601");
      for (const calendar of calendarObjects) {
        expect(value.withCalendar(calendar).calendarId).toBe("gregory");
      }
      expect(() => value.withCalendar("T99:99[u-ca=gregory]")).toThrow(
        RangeError
      );
      expect(() => value.withCalendar("bad[u-ca=gregory]")).toThrow(RangeError);
      expect(() => value.withCalendar({ calendar: "gregory" })).toThrow(
        TypeError
      );
    }
  });

  it("uses ICU era and month-code data", () => {
    const buddhist = new Temporal.PlainDate(2024, 3, 10, "buddhist");
    expect([buddhist.year, buddhist.era, buddhist.eraYear]).toEqual([
      2567,
      "be",
      2567,
    ]);

    const japanese = new Temporal.PlainDate(2024, 3, 10, "japanese");
    expect([japanese.year, japanese.era, japanese.eraYear]).toEqual([
      2024,
      "reiwa",
      6,
    ]);
    expect(japanese.with({ era: "reiwa", eraYear: 5 }).year).toBe(2023);
    expect(japanese.monthCode).toMatch(/^M\d{2}L?$/);
  });

  it("requires supported fields in with() for calendars without eras", () => {
    for (const calendar of ["chinese", "dangi"]) {
      const fields = { calendar, year: 1981, monthCode: "M12", day: 15 };
      const dateTime = Temporal.PlainDateTime.from(fields);
      const zoned = Temporal.ZonedDateTime.from({ ...fields, timeZone: "UTC" });
      for (const value of [Temporal.PlainDate.from(fields), dateTime, zoned]) {
        expect(() => value.with({ era: "ce", eraYear: 2025 })).toThrow(
          TypeError
        );
        expect(() => value.with({ day: undefined })).toThrow(TypeError);
        expect(value.with({ day: 16, era: "ce", eraYear: 2025 }).day).toBe(16);
      }

      expect(dateTime.with({ hour: 5 }).hour).toBe(5);
      expect(zoned.with({ offset: "+00:00" }).day).toBe(15);
    }
  });

  it("constrains or rejects date fields when creating calendar dates", () => {
    for (const [calendar, year, monthCode, lastDay] of [
      ["iso8601", 2019, "M02", 28],
      ["gregory", 2019, "M02", 28],
      ["indian", 1918, "M10", 30],
      ["persian", 1398, "M10", 30],
    ] as const) {
      const fields = { calendar, year, monthCode, day: 31, timeZone: "UTC" };
      for (const create of [
        (options?: { overflow: string }) =>
          Temporal.PlainDate.from(fields, options),
        (options?: { overflow: string }) =>
          Temporal.PlainDateTime.from(fields, options),
        (options?: { overflow: string }) =>
          Temporal.ZonedDateTime.from(fields, options),
      ]) {
        expect(create().day).toBe(lastDay);
        expect(() => create({ overflow: "reject" })).toThrow(RangeError);
      }
    }
    expect(
      Temporal.PlainDate.from(
        { year: 2019, month: 2, day: 31 },
        { overflow: "constrain" }
      ).day
    ).toBe(28);
    const date = Temporal.PlainDate.from("2020-01-01");
    expect(() =>
      Temporal.PlainDate.from(date, { overflow: "invalid" })
    ).toThrow(RangeError);
    expect(() => Temporal.PlainDate.from("2020-01-01", null)).toThrow(
      TypeError
    );
  });

  it("respects overflow options in with() for calendar dates", () => {
    for (const [calendar, year, monthCode, lastDay] of [
      ["iso8601", 2019, "M02", 28],
      ["gregory", 2019, "M02", 28],
      ["indian", 1918, "M10", 30],
    ] as const) {
      const fields = { calendar, year, monthCode, day: lastDay };
      for (const value of [
        Temporal.PlainDate.from(fields),
        Temporal.PlainDateTime.from(fields),
        Temporal.ZonedDateTime.from({ ...fields, timeZone: "UTC" }),
      ]) {
        expect(value.with({ day: 31 }).day).toBe(lastDay);
        expect(() => value.with({ day: 31 }, { overflow: "reject" })).toThrow(
          RangeError
        );
      }
    }

    const leap = Temporal.PlainDate.from("2023-03-22[u-ca=chinese]");
    expect(leap.with({ year: leap.year + 1 }).monthCode).toBe("M02");
    expect(() =>
      leap.with({ year: leap.year + 1 }, { overflow: "reject" })
    ).toThrow(RangeError);
  });

  it("respects overflow options in with() for date-time fields", () => {
    const values = [
      Temporal.PlainDateTime.from("2020-01-01T12:00"),
      Temporal.ZonedDateTime.from("2020-01-01T12:00[UTC]"),
    ];
    for (const value of values) {
      const updated = value.with({ hour: 25, minute: -1 });
      expect([updated.hour, updated.minute]).toEqual([23, 0]);
      expect(() => value.with({ hour: 25 }, { overflow: "reject" })).toThrow(
        RangeError
      );
    }
  });

  it("constrains large date and time fields", () => {
    for (const calendar of ["iso8601", "indian"]) {
      const fields = { calendar, year: 2020, month: 1000, day: 1000 };
      const date = Temporal.PlainDate.from(fields);
      expect(date.month).toBe(date.monthsInYear);
      expect(date.day).toBe(date.daysInMonth);
      expect(date.with({ day: 1e10 }, { overflow: "constrain" }).day).toBe(
        date.daysInMonth
      );
      expect(() =>
        Temporal.PlainDate.from(fields, { overflow: "reject" })
      ).toThrow(RangeError);
    }

    const fields = { year: 2020, month: 1, day: 1, hour: 25, minute: -1 };
    expect(Temporal.PlainDateTime.from(fields).hour).toBe(23);
    expect(
      Temporal.ZonedDateTime.from({ ...fields, timeZone: "UTC" }).minute
    ).toBe(0);
    expect(() =>
      Temporal.PlainDateTime.from(fields, { overflow: "reject" })
    ).toThrow(RangeError);
  });

  it("adds months through leap months in lunisolar calendars", () => {
    const newYear = new Temporal.PlainDate(2023, 1, 22, "chinese");
    const secondMonth = newYear.add({ months: 1 });
    const leapSecondMonth = secondMonth.add({ months: 1 });
    const thirdMonth = leapSecondMonth.add({ months: 1 });

    expect([newYear.monthCode, newYear.day]).toEqual(["M01", 1]);
    expect([secondMonth.toString(), secondMonth.monthCode]).toEqual([
      "2023-02-20",
      "M02",
    ]);
    expect([leapSecondMonth.toString(), leapSecondMonth.monthCode]).toEqual([
      "2023-03-22",
      "M02L",
    ]);
    expect([thirdMonth.toString(), thirdMonth.monthCode]).toEqual([
      "2023-04-20",
      "M03",
    ]);

    const dateTime = new Temporal.PlainDateTime(
      2023,
      1,
      22,
      12,
      30,
      0,
      0,
      0,
      0,
      "chinese"
    );
    const dateTimeSecondMonth = dateTime.add({ months: 1 });
    expect([
      dateTimeSecondMonth.monthCode,
      dateTimeSecondMonth.day,
      dateTimeSecondMonth.hour,
      dateTimeSecondMonth.minute,
    ]).toEqual(["M02", 1, 12, 30]);
    expect(dateTimeSecondMonth.subtract({ months: 1 }).monthCode).toBe("M01");
    const dateTimeAfter24Hours = dateTime.add({ hours: 24 });
    expect([dateTimeAfter24Hours.monthCode, dateTimeAfter24Hours.day]).toEqual([
      "M01",
      2,
    ]);

    const zonedDateTime = Temporal.ZonedDateTime.from(
      "2023-01-22T12:30[UTC][u-ca=chinese]"
    );
    const zonedDateTimeSecondMonth = zonedDateTime.add({ months: 1 });
    expect([
      zonedDateTimeSecondMonth.monthCode,
      zonedDateTimeSecondMonth.day,
      zonedDateTimeSecondMonth.hour,
      zonedDateTimeSecondMonth.minute,
    ]).toEqual(["M02", 1, 12, 30]);
    expect(zonedDateTimeSecondMonth.subtract({ months: 1 }).monthCode).toBe(
      "M01"
    );

    const beforeDaylightSaving = Temporal.ZonedDateTime.from(
      "2023-03-11T12:30[America/New_York][u-ca=chinese]"
    );
    expect(beforeDaylightSaving.add({ days: 1 }).hour).toBe(12);
    expect(beforeDaylightSaving.add({ hours: 24 }).hour).toBe(13);
  });
});
