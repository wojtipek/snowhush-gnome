export class Clone {
    constructor(props) { Object.assign(this, props); }
    destroy() { this.destroyed = true; }
}
export default {
    Clone,
    ActorAlign: {FILL: 0, START: 1, CENTER: 2, END: 3},
    EventType: {BUTTON_PRESS: 7, BUTTON_RELEASE: 8},
    BUTTON_PRIMARY: 1,
    EVENT_PROPAGATE: false,
    PickMode: {REACTIVE: 1},
};
