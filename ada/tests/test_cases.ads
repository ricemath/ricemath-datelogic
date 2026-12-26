with AUnit;
with AUnit.Test_Cases;

package Test_Cases is
   type Datelogic_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Datelogic_Test);
   overriding function Name (T : Datelogic_Test) return AUnit.Message_String;
end Test_Cases;
