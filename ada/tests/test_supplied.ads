with AUnit;
with AUnit.Test_Cases;

--  Tests of the Ada supplied module: the flag rules of src/parse_text/supplied.rs, edge cases and bad inputs.
package Test_Supplied is
   type Supplied_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Supplied_Test);
   overriding function Name (T : Supplied_Test) return AUnit.Message_String;
end Test_Supplied;
