with AUnit;
with AUnit.Test_Cases;

--  Edge cases and bad inputs of the arithmetic functions that need no Context or zone data.
package Test_Arithmetic is
   type Arithmetic_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Arithmetic_Test);
   overriding function Name (T : Arithmetic_Test) return AUnit.Message_String;
end Test_Arithmetic;
