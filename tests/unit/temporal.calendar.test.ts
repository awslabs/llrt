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

  it("reports unimplemented calendar operations without falling back to ISO", () => {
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
      const message = `Calendar ${calendar} is not implemented`;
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
          expect(() => value[field]).toThrow(message);
        }
        expect(() => value.with({ day: 11 })).toThrow(message);
      }
      expect(dateTime.hour).toBe(12);
      expect(zoned.hour).toBe(0);
      for (const operation of [
        () => date.add({ days: 1 }),
        () => date.subtract({ days: 1 }),
        () => date.until(date),
        () => date.since(date),
      ]) {
        expect(operation).toThrow(message);
      }

      const fields = { calendar, year: 2024, month: 3, day: 10 };
      for (const create of [
        () => Temporal.PlainDate.from(fields),
        () => Temporal.PlainDateTime.from(fields),
        () => Temporal.ZonedDateTime.from({ ...fields, timeZone: "UTC" }),
      ]) {
        expect(create).toThrow(message);
      }
      expect(() =>
        new Temporal.Duration(1).total({
          unit: "days",
          relativeTo: { calendar, year: 2024, month: 3, day: 10 },
        })
      ).toThrow(message);
    }

    const alias = Temporal.PlainDate.from("2024-03-10[u-ca=ethiopian]");
    expect(alias.calendarId).toBe("ethiopic");
    expect(() => alias.year).toThrow("Calendar ethiopic is not implemented");
    expect(() => new Temporal.PlainDate(2024, 3, 10, "unknown")).toThrow(
      RangeError
    );
  });
});
