describe("Constructor", () => {
  describe("Temporal.ZonedDateTime()", () => {
    it("Using Temporal.ZonedDateTime()", () => {
      const zdt = new Temporal.ZonedDateTime(0n, "America/New_York");
      expect(zdt.toString()).toBe(
        "1969-12-31T19:00:00-05:00[America/New_York]"
      );
    });
  });
});

describe("Static methods", () => {
  describe("Temporal.ZonedDateTime.compare()", () => {
    it("Using Temporal.ZonedDateTime.compare()", () => {
      const dt1 = Temporal.ZonedDateTime.from(
        "2021-08-01T01:00:00[Europe/London]"
      );
      const dt2 = Temporal.ZonedDateTime.from(
        "2021-08-02T00:00:00[Europe/London]"
      );
      expect(Temporal.ZonedDateTime.compare(dt1, dt2)).toBe(-1);

      const dt3 = Temporal.ZonedDateTime.from(
        "2021-08-01T00:00:00[Europe/London]"
      );
      expect(Temporal.ZonedDateTime.compare(dt1, dt3)).toBe(1);
    });

    it("Sorting an array of date-times #1", () => {
      const dateTimes = [
        Temporal.ZonedDateTime.from("2021-08-01T00:00:00[America/New_York]"),
        Temporal.ZonedDateTime.from("2021-08-01T00:00:00[Asia/Hong_Kong]"),
        Temporal.ZonedDateTime.from("2021-08-01T00:00:00[Europe/London]"),
      ];

      dateTimes.sort(Temporal.ZonedDateTime.compare);
      expect(dateTimes.map((d) => d.toString())).toStrictEqual([
        "2021-08-01T00:00:00+08:00[Asia/Hong_Kong]",
        "2021-08-01T00:00:00+01:00[Europe/London]",
        "2021-08-01T00:00:00-04:00[America/New_York]",
      ]);
    });

    it("Sorting an array of date-times #2", () => {
      const dateTimes = [
        Temporal.ZonedDateTime.from("2021-08-01T00:00:00[America/New_York]"),
        Temporal.ZonedDateTime.from("2021-08-01T00:00:00[Asia/Hong_Kong]"),
        Temporal.ZonedDateTime.from("2021-08-01T00:00:00[Europe/London]"),
      ];

      dateTimes.sort((a, b) =>
        Temporal.PlainDateTime.compare(a.toPlainDateTime(), b.toPlainDateTime())
      );
      expect(dateTimes.map((d) => d.toString())).toStrictEqual([
        "2021-08-01T00:00:00-04:00[America/New_York]",
        "2021-08-01T00:00:00+08:00[Asia/Hong_Kong]",
        "2021-08-01T00:00:00+01:00[Europe/London]",
      ]);
    });
  });

  describe("Temporal.ZonedDateTime.from()", () => {
    it("Creating a ZonedDateTime from an object", () => {
      // Year + month + day + hour + minute + second
      const zdt = Temporal.ZonedDateTime.from({
        timeZone: "America/New_York",
        year: 2021,
        month: 7,
        day: 1,
        hour: 12,
        minute: 34,
        second: 56,
      });
      expect(zdt.toString()).toBe(
        "2021-07-01T12:34:56-04:00[America/New_York]"
      );
    });

    it("Creating a ZonedDateTime from a string", () => {
      const zdt = Temporal.ZonedDateTime.from(
        "2021-07-01T12:34:56-04:00[America/New_York]"
      );
      // expect(zdt.toLocaleString()); // "7/1/2021, 12:34:56 PM EDT" (assuming en-US locale)

      // Time given as UTC, and converted to local
      const zdt2 = Temporal.ZonedDateTime.from(
        "2021-07-01T12:34:56Z[America/New_York]"
      );
      expect(zdt2.toString()).toBe(
        "2021-07-01T08:34:56-04:00[America/New_York]"
      );
    });

    it("Creating a ZonedDateTime from an ISO 8601 / RFC 3339 string", () => {
      const isoString = "2021-07-01T12:34:56+02:00";
      const instant = Temporal.Instant.from(isoString);
      const zdt = instant.toZonedDateTimeISO("America/New_York");
      expect(zdt.toString()).toBe(
        "2021-07-01T06:34:56-04:00[America/New_York]"
      );
    });

    it("Local time disambiguation", () => {
      const localTimeNotExist = "2024-03-10T02:05:00[America/New_York]";
      // For non-existent times, "compatible" is equivalent to "later"
      const zdt = Temporal.ZonedDateTime.from(localTimeNotExist);
      expect(zdt.toString()).toBe(
        "2024-03-10T03:05:00-04:00[America/New_York]"
      );

      // const zdt2 = Temporal.ZonedDateTime.from(localTimeNotExist, {
      //   disambiguation: "earlier",
      // });
      // expect(zdt2.toString()).toBe("2024-03-10T01:05:00-05:00[America/New_York]");

      const localTimeAmbiguous = "2024-11-03T01:05:00[America/New_York]";
      // For ambiguous times, "compatible" is equivalent to "earlier"
      const zdt3 = Temporal.ZonedDateTime.from(localTimeAmbiguous);
      expect(zdt3.toString()).toBe(
        "2024-11-03T01:05:00-04:00[America/New_York]"
      );

      // const zdt4 = Temporal.ZonedDateTime.from(localTimeAmbiguous, {
      //   disambiguation: "later",
      // });
      // expect(zdt4.toString()).toBe("2024-11-03T01:05:00-05:00[America/New_York]");
    });

    it("resolves date-only strings to the start of day regardless of disambiguation", () => {
      for (const [input, disambiguation, expected] of [
        [
          "1919-03-31[America/Toronto]",
          "earlier",
          "1919-03-31T00:30:00-04:00[America/Toronto]",
        ],
        [
          "1919-03-31[America/Toronto]",
          "reject",
          "1919-03-31T00:30:00-04:00[America/Toronto]",
        ],
        [
          "2011-12-30[Pacific/Apia]",
          "earlier",
          "2011-12-31T00:00:00+14:00[Pacific/Apia]",
        ],
        [
          "2010-11-07[America/St_Johns]",
          "later",
          "2010-11-07T00:00:00-02:30[America/St_Johns]",
        ],
        ["2020-01-01[+05:30]", "reject", "2020-01-01T00:00:00+05:30[+05:30]"],
      ]) {
        expect(
          Temporal.ZonedDateTime.from(input, { disambiguation }).toString()
        ).toBe(expected);
      }
      expect(() =>
        Temporal.ZonedDateTime.from("1919-03-31[America/Toronto]", {
          disambiguation: "bad",
        })
      ).toThrow(RangeError);
    });

    it("Rejects rounded HH:MM offsets in property bags", () => {
      expect(() =>
        Temporal.ZonedDateTime.from({
          year: 1970,
          month: 1,
          day: 1,
          offset: "-00:45",
          timeZone: "Africa/Monrovia",
        })
      ).toThrow(RangeError);
    });

    it("defaults an undefined offset option to reject", () => {
      const inputs = [
        "2020-11-01T04:00-07:00[America/Los_Angeles]",
        {
          year: 2020,
          month: 11,
          day: 1,
          hour: 4,
          offset: "-07:00",
          timeZone: "America/Los_Angeles",
        },
      ];
      for (const input of inputs) {
        expect(() =>
          Temporal.ZonedDateTime.from(input, { offset: undefined })
        ).toThrow(RangeError);
      }
    });

    it("reads and validates from options in order for every input type", () => {
      const zdt = Temporal.ZonedDateTime.from("2020-01-01T00:00[UTC]");
      for (const input of [
        zdt,
        "2020-01-01T00:00[UTC]",
        { year: 2020, month: 1, day: 1, timeZone: "UTC" },
      ]) {
        const calls = [];
        Temporal.ZonedDateTime.from(input, {
          get disambiguation() {
            calls.push("disambiguation");
            return "later";
          },
          get offset() {
            calls.push("offset");
            return "reject";
          },
          get overflow() {
            calls.push("overflow");
            return "constrain";
          },
        });
        expect(calls).toStrictEqual(["disambiguation", "offset", "overflow"]);
        expect(() =>
          Temporal.ZonedDateTime.from(input, { offset: "bad" })
        ).toThrow(RangeError);
        expect(() =>
          Temporal.ZonedDateTime.from(input, { disambiguation: "bad" })
        ).toThrow(RangeError);
        expect(() =>
          Temporal.ZonedDateTime.from(input, {
            get offset() {
              throw new Error("offset getter");
            },
          })
        ).toThrow("offset getter");
        expect(() =>
          Temporal.ZonedDateTime.from(input, {
            get disambiguation() {
              throw new Error("disambiguation getter");
            },
          })
        ).toThrow("disambiguation getter");
      }
      expect(
        Temporal.ZonedDateTime.from(zdt, { offset: "use" }).equals(zdt)
      ).toBe(true);
    });

    it("accepts hour-only offsets in property bags", () => {
      const zdt = Temporal.ZonedDateTime.from(
        { year: 2021, month: 8, day: 19, timeZone: "UTC", offset: "+01" },
        { offset: "use" }
      );
      expect(zdt.toInstant().toString()).toBe("2021-08-18T23:00:00Z");
    });
  });
});

describe("Instance methods", () => {
  const zdt1 = Temporal.ZonedDateTime.from("2020-01-01T12:00:00+00:00[UTC]");
  const zdt2 = Temporal.ZonedDateTime.from("2020-01-02T12:00:00+00:00[UTC]");

  it("preserves fixed-offset time zone identifiers across operations", () => {
    for (const [input, expected] of [
      ["-07:00", "-07:00"],
      ["+0530", "+05:30"],
      ["UTC", "UTC"],
    ]) {
      const zdt = new Temporal.ZonedDateTime(0n, input);
      expect(zdt.timeZoneId).toBe(expected);
      expect(zdt.withCalendar("gregory").timeZoneId).toBe(expected);
      expect(zdt.add({ days: 1 }).timeZoneId).toBe(expected);
      expect(zdt.withPlainTime("12:00").timeZoneId).toBe(expected);
      expect(Temporal.ZonedDateTime.from(zdt).timeZoneId).toBe(expected);
      expect(zdt.toString()).toContain(`[${expected}]`);
    }

    const fixed = Temporal.ZonedDateTime.from("2020-01-01T00:00[-07:00]");
    const changed = fixed.withCalendar("gregory");
    expect(changed.epochNanoseconds).toBe(fixed.epochNanoseconds);
    expect(changed.timeZoneId).toBe("-07:00");
    expect(
      Temporal.ZonedDateTime.from({
        year: 2020,
        month: 1,
        day: 1,
        timeZone: "-07:00",
      }).timeZoneId
    ).toBe("-07:00");
    expect(fixed.withTimeZone("+0530").timeZoneId).toBe("+05:30");
  });

  it("calculates hours in the local day across time zone transitions", () => {
    for (const [input, hours] of [
      ["2024-01-10T12:00[America/New_York]", 24],
      ["2024-03-10T12:00[America/New_York]", 23],
      ["2024-11-03T12:00[America/New_York]", 25],
      ["2020-10-04T12:00[Australia/Lord_Howe]", 23.5],
      ["1919-03-30T12:00[America/Toronto]", 23.5],
      ["1919-03-31T12:00[America/Toronto]", 23.5],
      ["2011-12-29T12:00[Pacific/Apia]", 24],
    ]) {
      expect(Temporal.ZonedDateTime.from(input).hoursInDay).toBe(hours);
    }
  });

  it("finds the start of day even when midnight is skipped or repeated", () => {
    const skipped = Temporal.ZonedDateTime.from(
      "1919-03-31T12:00[America/Toronto][u-ca=gregory]"
    );
    const start = skipped.startOfDay();
    expect(start.toPlainDateTime().toString()).toBe("1919-03-31T00:30:00");
    expect(start.calendarId).toBe("gregory");
    expect(skipped.withPlainTime().epochMilliseconds).toBe(
      start.epochMilliseconds
    );
    expect(skipped.withPlainTime(undefined).epochMilliseconds).toBe(
      start.epochMilliseconds
    );
    expect(skipped.withPlainTime(new Temporal.PlainTime()).toString()).toBe(
      "1919-03-31T01:00:00-04:00[America/Toronto]"
    );
    const repeated = Temporal.ZonedDateTime.from(
      "2010-11-07T23:00[America/St_Johns]"
    );
    expect(repeated.startOfDay().toString()).toBe(
      "2010-11-07T00:00:00-02:30[America/St_Johns]"
    );
  });

  it("replaces the plain time using compatible disambiguation", () => {
    const spring = Temporal.ZonedDateTime.from(
      "2024-03-10T12:00[America/New_York]"
    );
    expect(spring.withPlainTime({ hour: 2, minute: 30 }).toString()).toBe(
      "2024-03-10T03:30:00-04:00[America/New_York]"
    );
    const fall = Temporal.ZonedDateTime.from(
      "2024-11-03T12:00[America/New_York]"
    );
    expect(fall.withPlainTime("01:30").toString()).toBe(
      "2024-11-03T01:30:00-04:00[America/New_York]"
    );
    expect(() => fall.withPlainTime(null)).toThrow(TypeError);
  });

  it("respects overflow options in add() and subtract()", () => {
    const january = Temporal.ZonedDateTime.from("2019-01-31T12:00[UTC]");
    const march = Temporal.ZonedDateTime.from("2019-03-31T12:00[UTC]");
    expect(january.add({ months: 1 }).day).toBe(28);
    expect(march.subtract({ months: 1 }).day).toBe(28);
    expect(() =>
      january.add({ months: 1, hours: 24 }, { overflow: "reject" })
    ).toThrow(RangeError);
    expect(() => march.subtract({ months: 1 }, { overflow: "reject" })).toThrow(
      RangeError
    );

    expect(() => zdt1.add({ hours: 1 }, { overflow: "invalid" })).toThrow(
      RangeError
    );
    expect(() => zdt1.subtract({ hours: 1 }, null)).toThrow(TypeError);
  });

  describe("Temporal.ZonedDateTime.prototype.add()", () => {
    it("Adding a duration", () => {
      const start = Temporal.ZonedDateTime.from(
        "2021-11-01T12:34:56-04:00[America/New_York]"
      );
      const end = start.add({
        years: 1,
        months: 2,
        weeks: 3,
        days: 4,
        hours: 5,
        minutes: 6,
        seconds: 7,
        milliseconds: 8,
      });
      expect(end.toString()).toBe(
        "2023-01-26T17:41:03.008-05:00[America/New_York]"
      );
    });
  });

  describe("Temporal.ZonedDateTime.prototype.equals()", () => {
    it("Using equals()", () => {
      // Asia/Kolkata and Asia/Calcutta are aliases of each other
      const dt1 = Temporal.ZonedDateTime.from(
        "2021-07-01T12:34:56+05:30[Asia/Kolkata]"
      );
      const dt2 = Temporal.ZonedDateTime.from(
        "2021-07-01T12:34:56+05:30[Asia/Calcutta]"
      );
      expect(dt1.equals(dt2)).toBe(true);

      const dt3 = Temporal.ZonedDateTime.from(
        "2021-07-01T12:34:56+05:30[+05:30]"
      );
      expect(dt1.equals(dt3)).toBe(false);

      const dt4 = Temporal.ZonedDateTime.from(
        "2021-07-01T12:34:56+05:30[Asia/Kolkata][u-ca=buddhist]"
      );
      expect(dt1.equals(dt4)).toBe(false);
    });

    it("Testing if two time zone identifiers are equivalent", () => {
      function sameTimeZone(timeZone1, timeZone2) {
        const dt1 = Temporal.ZonedDateTime.from({
          year: 2021,
          month: 7,
          day: 1,
          timeZone: timeZone1,
        });
        const dt2 = Temporal.ZonedDateTime.from({
          year: 2021,
          month: 7,
          day: 1,
          timeZone: timeZone2,
        });
        return dt1.equals(dt2);
      }

      expect(sameTimeZone("Asia/Kolkata", "Asia/Calcutta")).toBe(true);
      expect(sameTimeZone("Asia/Shanghai", "Asia/Taipei")).toBe(false);
      expect(sameTimeZone("Africa/Abidjan", "Atlantic/Reykjavik")).toBe(false);
    });
  });

  describe("Temporal.ZonedDateTime.prototype.getTimeZoneTransition()", () => {
    it("Finding the next time zone transition", () => {
      const dt = Temporal.ZonedDateTime.from(
        "2024-01-01T00-05:00[America/New_York]"
      );
      const transition = dt.getTimeZoneTransition("next");
      expect(transition.toString()).toBe(
        "2024-03-10T03:00:00-04:00[America/New_York]"
      );

      const transition2 = transition.getTimeZoneTransition("next");
      expect(transition2.toString()).toBe(
        "2024-11-03T01:00:00-05:00[America/New_York]"
      );

      const transition3 = dt.getTimeZoneTransition("previous");
      expect(transition3.toString()).toBe(
        "2023-11-05T01:00:00-05:00[America/New_York]"
      );

      const dt2 = Temporal.ZonedDateTime.from("2024-01-01T00Z[UTC]");
      expect(dt2.getTimeZoneTransition("next")).toBe(null);
    });
  });

  describe("Temporal.ZonedDateTime.prototype.round()", () => {
    it("Rounding off small units", () => {
      const zdt = Temporal.ZonedDateTime.from(
        "2021-07-01T12:34:56.123456789[America/New_York]"
      );
      const nearestMillisecond = zdt.round("millisecond");
      expect(nearestMillisecond.toString()).toBe(
        "2021-07-01T12:34:56.123-04:00[America/New_York]"
      );

      const nearestHalfHour = zdt.round({
        smallestUnit: "minute",
        roundingIncrement: 30,
      });
      expect(nearestHalfHour.toString()).toBe(
        "2021-07-01T12:30:00-04:00[America/New_York]"
      );

      const nextDay = zdt.round({ smallestUnit: "day", roundingMode: "ceil" });
      expect(nextDay.toString()).toBe(
        "2021-07-02T00:00:00-04:00[America/New_York]"
      );
    });

    it("Ambiguity after rounding", () => {
      const zdt = Temporal.ZonedDateTime.from(
        "2024-03-10T01:00:00-05:00[America/New_York]"
      );
      const rounded = zdt.round({ smallestUnit: "hour", roundingIncrement: 2 });
      // The result is supposed to be 2024-03-10T02:00:00-05:00[America/New_York],
      // but this time does not exist. `disambiguation: "compatible"` tells us to move
      // forward by 1 hour.
      expect(rounded.toString()).toBe(
        "2024-03-10T03:00:00-04:00[America/New_York]"
      );
    });
  });

  describe("Temporal.ZonedDateTime.prototype.since()", () => {
    it("Offset transitions", () => {
      const start = Temporal.ZonedDateTime.from(
        "2024-11-03T01:00:00-04:00[America/New_York]"
      );
      const end = Temporal.ZonedDateTime.from(
        "2024-11-04T01:00:00-05:00[America/New_York]"
      );
      expect(end.since(start).toString()).toBe("PT25H");
      expect(end.since(start, { largestUnit: "days" }).toString()).toBe("P1D"); // WebMDN's prediction of "PT1D" is probably wrong.

      const start2 = Temporal.ZonedDateTime.from(
        "2024-03-10T01:00:00-05:00[America/New_York]"
      );
      const end2 = Temporal.ZonedDateTime.from(
        "2024-03-11T01:00:00-04:00[America/New_York]"
      );
      expect(end2.since(start2).toString()).toBe("PT23H");
      expect(end2.since(start2, { largestUnit: "days" }).toString()).toBe(
        "P1D"
      ); // WebMDN's prediction of "PT1D" is probably wrong.
    });

    it("Different time zones", () => {
      const start = Temporal.ZonedDateTime.from(
        "2024-11-03T01:00:00-04:00[America/New_York]"
      );
      // Peru does not use DST so its offset remains -05:00 year-round
      const end = Temporal.ZonedDateTime.from(
        "2024-11-04T01:00:00-05:00[America/Lima]"
      );

      expect(end.since(start).toString()).toBe("PT25H");
      expect(() => {
        end.since(start, { largestUnit: "days" }); // RangeError: time zones "America/Lima" and "America/New_York" aren't compatible
      }).toThrow();

      expect(
        end
          .withTimeZone("America/New_York")
          .since(start, { largestUnit: "days" })
          .toString()
      ).toBe("P1D");
      expect(
        end
          .since(start.withTimeZone("America/Lima"), { largestUnit: "days" })
          .toString()
      ).toBe("P1DT1H"); // WebMDN's prediction of "P1D1H" is probably wrong.
    });
  });

  describe("Temporal.ZonedDateTime.prototype.subtract()", () => {
    it("Subtracting a duration", () => {
      const start = Temporal.ZonedDateTime.from(
        "2021-01-01T12:34:56-05:00[America/New_York]"
      );
      const end = start.subtract({
        years: 1,
        months: 2,
        weeks: 3,
        days: 4,
        hours: 5,
        minutes: 6,
        seconds: 7,
        milliseconds: 8,
      });
      expect(end.toString()).toBe(
        "2019-10-07T07:28:48.992-04:00[America/New_York]"
      );
    });
  });

  describe("Temporal.ZonedDateTime.prototype.toInstant()", () => {
    it("Using toInstant()", () => {
      const zdt = Temporal.ZonedDateTime.from(
        "2021-07-01T12:34:56.987654321-04:00[America/New_York]"
      );
      const instant = zdt.toInstant();
      expect(instant.toString()).toBe("2021-07-01T16:34:56.987654321Z");
    });
  });

  describe("Temporal.ZonedDateTime.prototype.toJSON()", () => {
    it("Using toJSON()", () => {
      const zdt = Temporal.ZonedDateTime.from({
        year: 2021,
        month: 8,
        day: 1,
        timeZone: "America/New_York",
      });
      const zdtStr = zdt.toJSON();
      expect(zdtStr.toString()).toBe(
        "2021-08-01T00:00:00-04:00[America/New_York]"
      );
      const zdt2 = Temporal.ZonedDateTime.from(zdtStr);
    });
  });

  describe("Temporal.ZonedDateTime.prototype.toPlainDate()", () => {
    it("Using toPlainDate()", () => {
      const zdt = Temporal.ZonedDateTime.from(
        "2021-07-01T12:34:56.987654321-04:00[America/New_York]"
      );
      const plainDate = zdt.toPlainDate();
      expect(plainDate.toString()).toBe("2021-07-01");
    });
  });

  describe("Temporal.ZonedDateTime.prototype.toPlainDateTime()", () => {
    it("Using toPlainDateTime()", () => {
      const zdt = Temporal.ZonedDateTime.from(
        "2021-07-01T12:34:56.987654321-04:00[America/New_York]"
      );
      const plainDateTime = zdt.toPlainDateTime();
      expect(plainDateTime.toString()).toBe("2021-07-01T12:34:56.987654321");
    });
  });

  describe("Temporal.ZonedDateTime.prototype.toPlainTime()", () => {
    it("Using toPlainTime()", () => {
      const zdt = Temporal.ZonedDateTime.from(
        "2021-07-01T12:34:56.987654321-04:00[America/New_York]"
      );
      const plainTime = zdt.toPlainTime();
      expect(plainTime.toString()).toBe("12:34:56.987654321");
    });
  });

  describe("Temporal.ZonedDateTime.prototype.toString()", () => {
    it("Using toString()", () => {
      const zdt = Temporal.ZonedDateTime.from(
        "2021-08-01T12:34:56[America/New_York]"
      );
      expect(zdt.toString()).toBe(
        "2021-08-01T12:34:56-04:00[America/New_York]"
      );
    });

    it("Even for the UTC time zone, the offset is +00:00, not Z", () => {
      const zdt = Temporal.ZonedDateTime.from("2021-08-01T12:34:56[UTC]");
      expect(zdt.toString()).toBe("2021-08-01T12:34:56+00:00[UTC]");
    });
  });

  describe("Temporal.ZonedDateTime.prototype.until()", () => {
    it("until() returns correct duration", () => {
      const flight = Temporal.ZonedDateTime.from(
        "2024-12-21T13:31:00-05:00[America/New_York]"
      );
      const now =
        Temporal.Now.zonedDateTimeISO("America/New_York").round("second");
      if (Temporal.ZonedDateTime.compare(flight, now) < 0) {
        console.error(
          "The flight is already in the past. The result may not make sense."
        );
      }
      const duration = now.until(flight, { largestUnit: "days" });
      expect(`The flight is in ${duration.toLocaleString("en-US")}`);
    });
  });

  describe("Temporal.ZonedDateTime.prototype.valueOf()", () => {
    it("valueOf() throws a TypeError", () => {
      const zdt1 = Temporal.ZonedDateTime.from(
        "2022-01-01T00:00:00[America/New_York]"
      );
      const zdt2 = Temporal.ZonedDateTime.from(
        "2022-07-01T00:00:00[America/New_York]"
      );
      expect(() => {
        zdt1 > zdt2; // TypeError: can't convert ZonedDateTime to primitive type
      }).toThrow();
      expect(Temporal.ZonedDateTime.compare(zdt1, zdt2)).toBe(-1);

      expect(() => {
        zdt2 - zdt1; // TypeError: can't convert ZonedDateTime to primitive type
      }).toThrow();
      expect(zdt2.since(zdt1).toString()).toBe("PT4343H");
    });
  });

  describe("Temporal.ZonedDateTime.prototype.with()", () => {
    it("Using with()", () => {
      const zdt = Temporal.ZonedDateTime.from(
        "2021-07-01T12:34:56[America/New_York]"
      );
      const newZDT = zdt.with({ hour: 13 });
      expect(newZDT.toString()).toBe(
        "2021-07-01T13:34:56-04:00[America/New_York]"
      );
    });

    it("reads and validates options in specification order", () => {
      const zdt = Temporal.ZonedDateTime.from("2020-01-31T12:00[UTC]");
      const calls = [];
      const options = {
        get disambiguation() {
          calls.push("disambiguation");
          return undefined;
        },
        get offset() {
          calls.push("offset");
          return undefined;
        },
        get overflow() {
          calls.push("overflow");
          return "constrain";
        },
      };
      expect(zdt.with({ month: 2 }, options).day).toBe(29);
      expect(calls).toStrictEqual(["disambiguation", "offset", "overflow"]);
      expect(() => zdt.with({ month: 2 }, { overflow: "reject" })).toThrow(
        RangeError
      );
      expect(() => zdt.with({ day: 1 }, { disambiguation: "bad" })).toThrow(
        RangeError
      );
      expect(() => zdt.with({ day: 1 }, { offset: "bad" })).toThrow(RangeError);
      expect(() => zdt.with({ day: 1 }, null)).toThrow(TypeError);
      const error = new Error("option getter");
      expect(() =>
        zdt.with(
          { day: 1 },
          {
            get disambiguation() {
              throw error;
            },
          }
        )
      ).toThrow("option getter");
    });

    describe("Offset during date changes", () => {
      it("By default", () => {
        const zdt = Temporal.ZonedDateTime.from(
          "2021-07-01T12:00:00-04:00[America/New_York]"
        );
        const newZDT = zdt.with({ month: 12 });
        // The offset is recalculated to -05:00
        expect(newZDT.toString()).toBe(
          "2021-12-01T12:00:00-05:00[America/New_York]"
        );
      });

      it("And if you set the time to within the DST transition, the offset is used to resolve the ambiguity", () => {
        const zdt = Temporal.ZonedDateTime.from(
          "2024-11-02T01:05:00-04:00[America/New_York]"
        );
        const newZDT = zdt.with({ day: 3 });
        expect(newZDT.toString()).toBe(
          "2024-11-03T01:05:00-04:00[America/New_York]"
        );

        const zdt2 = Temporal.ZonedDateTime.from(
          "2024-11-04T01:05:00-05:00[America/New_York]"
        );
        const newZDT2 = zdt2.with({ day: 3 });
        expect(newZDT2.toString()).toBe(
          "2024-11-03T01:05:00-05:00[America/New_York]"
        );
      });

      it("If you use offset: `use`, then the offset will be used as-is to obtain the exact time first, and then recalculate the offset", () => {
        const zdt = Temporal.ZonedDateTime.from(
          "2021-07-01T12:00:00-04:00[America/New_York]"
        );
        const newZDT = zdt.with({ month: 12 }, { offset: "use" });
        // The offset is recalculated to -05:00, but the wall-clock time changes
        expect(newZDT.toString()).toBe(
          "2021-12-01T11:00:00-05:00[America/New_York]"
        );
      });

      it("You can also set offset: `reject` to throw an error if the original offset is invalid, forcing an explicit new offset to be specified", () => {
        const zdt = Temporal.ZonedDateTime.from(
          "2021-07-01T12:00:00-04:00[America/New_York]"
        );

        expect(() => {
          zdt.with({ month: 12 }, { offset: "reject" });
          // RangeError: date-time can't be represented in the given time zone
        }).toThrow();
        expect(
          zdt
            .with({ month: 12, offset: "-05:00" }, { offset: "reject" })
            .toString()
        ).toBe("2021-12-01T12:00:00-05:00[America/New_York]");
      });
    });
  });

  describe("Temporal.ZonedDateTime.prototype.withTimeZone()", () => {
    it("Using withTimeZone()", () => {
      const meetingTime = Temporal.ZonedDateTime.from(
        "2021-08-01T12:00[America/New_York]"
      );
      const meetingTimeInParis = meetingTime.withTimeZone("Europe/Paris");
      expect(meetingTimeInParis.toString()).toBe(
        "2021-08-01T18:00:00+02:00[Europe/Paris]"
      );
    });

    it("Replacing the time zone while keeping the same wall-clock time", () => {
      const meetingTime = Temporal.ZonedDateTime.from(
        "2021-08-01T12:00[America/New_York]"
      );
      const meetingTimeInParis = meetingTime
        .toPlainDateTime()
        .toZonedDateTime("Europe/Paris");
      expect(meetingTimeInParis.toString()).toBe(
        "2021-08-01T12:00:00+02:00[Europe/Paris]"
      );
    });

    it("accepts a zoned date-time string while preserving the instant", () => {
      const zdt = new Temporal.ZonedDateTime(0n, "UTC");
      const result = zdt.withTimeZone(
        "1994-11-05T08:15:30-05:00[America/New_York]"
      );
      expect(result.toString()).toBe(
        "1969-12-31T19:00:00-05:00[America/New_York]"
      );
      expect(result.epochMilliseconds).toBe(zdt.epochMilliseconds);
      expect(result.calendarId).toBe(zdt.calendarId);
    });

    it("accepts fixed offsets and rejects invalid time zones", () => {
      const zdt = new Temporal.ZonedDateTime(0n, "UTC");
      expect(zdt.withTimeZone("+05:30").offset).toBe("+05:30");
      expect(() => zdt.withTimeZone("Not/A_Time_Zone")).toThrow(RangeError);
    });

    it("accepts compact fixed offsets and rejects invalid ones", () => {
      const zdt = new Temporal.ZonedDateTime(0n, "UTC");
      expect(zdt.withTimeZone("+0530").offset).toBe("+05:30");
      expect(zdt.withTimeZone("-0330").offset).toBe("-03:30");
      expect(new Temporal.ZonedDateTime(0n, "+0530").offset).toBe("+05:30");
      for (const offset of [
        "+2400",
        "+0560",
        "+05a0",
        "+0é0",
        "+05:30:00",
        "+053000",
        "+05:30:00.000",
      ]) {
        expect(() => zdt.withTimeZone(offset)).toThrow(RangeError);
      }
    });
  });
});

describe("Instance properties", () => {
  const zdt = Temporal.ZonedDateTime.from("2020-01-01T12:00:00[UTC]");

  it("should have correct date and time properties", () => {
    expect(zdt.year).toBe(2020);
    expect(zdt.month).toBe(1);
    expect(zdt.day).toBe(1);
    expect(zdt.hour).toBe(12);
    expect(zdt.minute).toBe(0);
    expect(zdt.second).toBe(0);
    expect(zdt.millisecond).toBe(0);
    expect(zdt.offset).toBe("+00:00");

    expect(typeof zdt.epochMilliseconds).toBe("number");
    expect(zdt.epochMilliseconds).toBeGreaterThan(0);
    expect(typeof zdt.epochNanoseconds).toBe("bigint");
    expect(zdt.epochNanoseconds).toBeGreaterThan(0n);

    expect(zdt.dayOfYear).toBe(1);
    expect(zdt.daysInMonth).toBe(31);
    expect(zdt.daysInYear).toBe(366);
    expect(zdt.inLeapYear).toBe(true);
  });

  it("reports the exact time-zone offset in nanoseconds", () => {
    for (const [input, expected] of [
      ["2024-01-01T12:00[UTC]", 0],
      ["2024-01-01T12:00[+05:45]", 20_700_000_000_000],
      ["2024-01-01T12:00[America/New_York]", -18_000_000_000_000],
      ["2024-07-01T12:00[America/New_York]", -14_400_000_000_000],
      ["1952-10-15T12:00[Pacific/Niue]", -40_780_000_000_000],
    ] as const) {
      const value = Temporal.ZonedDateTime.from(input);
      expect(typeof value.offsetNanoseconds).toBe("number");
      expect(value.offsetNanoseconds).toBe(expected);
    }

    const descriptor = Object.getOwnPropertyDescriptor(
      Temporal.ZonedDateTime.prototype,
      "offsetNanoseconds"
    );
    expect(descriptor?.get).toBeTypeOf("function");
    expect(descriptor?.set).toBeUndefined();
    expect(() => descriptor?.get?.call({})).toThrow(TypeError);
    expect(
      new Temporal.ZonedDateTime(0n, "UTC", "buddhist").offsetNanoseconds
    ).toBe(0);
  });

  it("reports the calendar month code for the local date", () => {
    for (const calendar of ["iso8601", "gregory"]) {
      for (let month = 1; month <= 12; month++) {
        const value = Temporal.ZonedDateTime.from({
          calendar,
          timeZone: "UTC",
          year: 2024,
          month,
          day: 1,
        });
        expect(value.monthCode).toBe(`M${String(month).padStart(2, "0")}`);
      }

      const local = new Temporal.ZonedDateTime(
        0n,
        "America/New_York",
        calendar
      );
      expect(local.monthCode).toBe("M12");
    }

    const descriptor = Object.getOwnPropertyDescriptor(
      Temporal.ZonedDateTime.prototype,
      "monthCode"
    );
    expect(descriptor?.get).toBeTypeOf("function");
    expect(descriptor?.set).toBeUndefined();
    expect(() => descriptor?.get?.call({})).toThrow(TypeError);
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
      const value = new Temporal.ZonedDateTime(0n, "UTC", calendar);
      expect(value.monthCode).toMatch(/^M\d{2}L?$/);
    }
  });

  it("reports ISO week fields across year and time-zone boundaries", () => {
    for (const [date, dayOfWeek, weekOfYear, yearOfWeek] of [
      ["2019-12-29", 7, 52, 2019],
      ["2019-12-30", 1, 1, 2020],
      ["2021-01-01", 5, 53, 2020],
      ["2021-01-04", 1, 1, 2021],
    ] as const) {
      const value = Temporal.ZonedDateTime.from(`${date}T12:00[UTC]`);
      expect(value.dayOfWeek).toBe(dayOfWeek);
      expect(value.weekOfYear).toBe(weekOfYear);
      expect(value.yearOfWeek).toBe(yearOfWeek);
      expect(value.daysInWeek).toBe(7);
      expect(value.monthsInYear).toBe(12);
    }

    const utc = new Temporal.ZonedDateTime(0n, "UTC");
    const newYork = new Temporal.ZonedDateTime(0n, "America/New_York");
    expect([utc.dayOfWeek, utc.weekOfYear, utc.yearOfWeek]).toEqual([
      4, 1, 1970,
    ]);
    expect([newYork.dayOfWeek, newYork.weekOfYear, newYork.yearOfWeek]).toEqual(
      [3, 1, 1970]
    );
  });

  it("reports Gregorian and ICU calendar fields", () => {
    const gregory = Temporal.ZonedDateTime.from(
      "2021-01-01T12:00[UTC][u-ca=gregory]"
    );
    expect(gregory.dayOfWeek).toBe(5);
    expect(gregory.daysInWeek).toBe(7);
    expect(gregory.monthsInYear).toBe(12);
    expect(gregory.weekOfYear).toBeUndefined();
    expect(gregory.yearOfWeek).toBeUndefined();

    const buddhist = new Temporal.ZonedDateTime(0n, "UTC", "buddhist");
    expect([buddhist.year, buddhist.era, buddhist.eraYear]).toEqual([
      2513,
      "be",
      2513,
    ]);
    expect(buddhist.daysInWeek).toBe(7);
    expect(buddhist.monthsInYear).toBe(12);
    expect(buddhist.weekOfYear).toBeUndefined();
    expect(buddhist.yearOfWeek).toBeUndefined();
  });

  it("has correct toStringTag", () => {
    expect(Object.prototype.toString.call(zdt)).toBe(
      "[object Temporal.ZonedDateTime]"
    );
  });
});
