/**
 * `answerValidation/videoProgress.cy.js` ported to the prototype viewer on the cells core (#2934):
 * each load is sent to the prototype (`usePrototype`).
 */
import { knownFailure } from "./prototype";
describe("Prototype Video progress tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    if (!Cypress.env("SKIP_YOUTUBE_TESTS")) {
        knownFailure(
            "#3002",
            "the cells core's <video> has no props duration, time, state, secondsWatched, fractionWatched (CORE-REQUESTS row 66)",
            "Credit for watching video",
            () => {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `
    <video name="v" width="560 px" youtube="tJ4ypc5L6uU" />

    <p name="pDuration">Duration: $v.duration</p>
    <p>Time: <number extend="$v.time" name="time" /></p>
    <p>State: <text extend="$v.state" name="state" /></p>
    
    <p>Seconds watched: <number displayDecimals="0" name="seconds">$v.secondsWatched</number></p>
    <p>Video progress: <number displayDecimals="1" name="progress">$v.fractionWatched*100</number>%</p>

    <p>Credit achieved: <number displayDecimals="3" name="credit">$_document1.creditAchieved</number></p>
    
    
    <answer hide name="answer1">
      <award credit="$v.fractionWatched"><when>true</when></award>
    </answer>
    
    <callAction triggerWith="$v" target="$answer1" actionName="submitAnswer" />

    <p>Control with actions:
      <callAction target="$v" actionName="playVideo" name="play"><label>Play</label></callAction>
      <callAction target="$v" actionName="pauseVideo" name="pause"><label>Pause</label></callAction>
    </p>
    <p>Skip to time 157: <updateValue target="$v.time" newValue="157" name="skip1"><label>Skip 1</label></updateValue></p>
    <p>Skip to time 57: <updateValue target="$v.time" newValue="57" name="skip2"><label>Skip 2</label></updateValue></p>
  
    `,
                        },
                        "*",
                    );
                });

                let credit;

                // Wait for the YouTube iframe to exist and be visible
                cy.get('iframe[src*="youtube.com"]').should("be.visible");

                cy.get("#pDuration").should("have.text", "Duration: 300");
                cy.get("#seconds").should("have.text", "0");
                cy.get("#progress").should("have.text", "0");
                cy.get("#credit").should("have.text", "0");

                cy.get("#play").click();

                cy.get("#time").contains("5");
                cy.get("#pause").click();

                cy.get("#seconds").should("have.text", "5");
                cy.get("#credit").should("not.have.text", "0");

                cy.get("#credit")
                    .invoke("text")
                    .then((text) => {
                        credit = Number(text);
                        expect(credit).gte(0.016).lte(0.018);
                    });

                cy.get("#progress")
                    .invoke("text")
                    .then((text) => {
                        expect(Number(text)).eq(Math.round(credit * 1000) / 10);
                    });

                cy.get("#play").click();

                cy.get("#time").contains("7");
                cy.get("#pause").click();

                cy.get("#seconds")
                    .should("have.text", "7")
                    .then(() => {
                        // put inside then so that get updated value of local variable credit
                        cy.get("#credit").should("not.have.text", `${credit}`);
                    });

                cy.get("#credit")
                    .invoke("text")
                    .then((text) => {
                        credit = Number(text);
                        expect(credit).gte(0.023).lte(0.025);
                    });

                cy.get("#progress")
                    .invoke("text")
                    .then((text) => {
                        expect(Number(text)).eq(Math.round(credit * 1000) / 10);
                    });

                cy.get("#skip1").click();
                cy.get("#time").contains("157");

                cy.get("#seconds").should("have.text", "7");

                cy.get("#credit")
                    .invoke("text")
                    .then((text) => {
                        expect(Number(text)).eq(credit);
                    });

                cy.get("#progress")
                    .invoke("text")
                    .then((text) => {
                        expect(Number(text)).eq(Math.round(credit * 1000) / 10);
                    });

                cy.get("#play").click();

                cy.get("#time").contains("160");
                cy.get("#skip2").click();

                cy.get("#time").contains("59");

                cy.get("#pause").click();

                cy.get("#seconds")
                    .contains(/1(2|3)/)
                    .then(() => {
                        // put inside then so that get updated value of local variable credit
                        cy.get("#credit").should("not.have.text", `${credit}`);
                        cy.get("#credit").should("not.contain", `3`); // should contain a 3 after the intermediate skip
                    });

                cy.get("#credit")
                    .invoke("text")
                    .then((text) => {
                        credit = Number(text);
                        expect(credit).gte(0.04).lte(0.045);
                    });

                cy.get("#progress")
                    .invoke("text")
                    .then((text) => {
                        expect(Number(text)).eq(Math.round(credit * 1000) / 10);
                    });

                cy.get("#skip1").click();
                cy.get("#time").contains("157");

                cy.get("#seconds").contains(/1(2|3)/);

                cy.get("#credit")
                    .invoke("text")
                    .then((text) => {
                        expect(Number(text)).eq(credit);
                    });

                cy.get("#progress")
                    .invoke("text")
                    .then((text) => {
                        expect(Number(text)).eq(Math.round(credit * 1000) / 10);
                    });

                cy.get("#play").click();

                cy.get("#time").contains("159");
                cy.get("#pause").click();
                cy.get("#state").contains("stopped");

                cy.get("#seconds").contains(/1(2|3)/);
                cy.get("#credit")
                    .invoke("text")
                    .then((text) => {
                        expect(Number(text)).eq(credit);
                    });

                cy.get("#progress")
                    .invoke("text")
                    .then((text) => {
                        expect(Number(text)).eq(Math.round(credit * 1000) / 10);
                    });

                cy.wait(200); // for some reason seems to occasionally miss clicking play
                cy.get("#play").click();

                cy.get("#time").contains("162");
                cy.get("#pause").click();

                cy.get("#seconds")
                    .contains(/1(4|5)/)
                    .then(() => {
                        // put inside then so that get updated value of local variable credit
                        cy.get("#credit").should("not.have.text", `${credit}`);
                    });

                cy.get("#credit")
                    .invoke("text")
                    .then((text) => {
                        credit = Number(text);
                        expect(credit).gte(0.046).lte(0.052);
                    });

                cy.get("#progress")
                    .invoke("text")
                    .then((text) => {
                        expect(Number(text)).eq(Math.round(credit * 1000) / 10);
                    });
            },
        );
    }
});
