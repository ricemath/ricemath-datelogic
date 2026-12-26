with AUnit;
with AUnit.Test_Cases;

--  Replay of the scenarios of spec/features/ against the Ada calendar module, bad-input checks,
--  and the coverage check of docs/language-surface.md.
package Test_Calendar is
   type Calendar_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Calendar_Test);
   overriding function Name (T : Calendar_Test) return AUnit.Message_String;
end Test_Calendar;
