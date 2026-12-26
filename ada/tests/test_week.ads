with AUnit;
with AUnit.Test_Cases;

--  Replay of the week scenarios of spec/features/ against the Ada week module, edge cases and bad inputs.
package Test_Week is
   type Week_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Week_Test);
   overriding function Name (T : Week_Test) return AUnit.Message_String;
end Test_Week;
