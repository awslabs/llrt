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
